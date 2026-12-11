#!/usr/bin/env python3
"""Prüft die Datei der Pipeline auf die Fehler, die GitHub nicht annimmt.

WHAT: liest `.github/workflows/*.yml` und prüft vier Regeln:
      ein `with:`-Abschnitt gehört zu einem Schritt mit `uses:`, ein
      `schedule:` gehört zur Datei und nicht zu einem Job, jeder Ausdruck
      `matrix.<name>` nennt einen Schlüssel, den die Matrix des Jobs auch
      wirklich hat, und jeder Job mit Schritten nennt die Shell, in der
      diese Schritte laufen.
WHY: GitHub lehnt eine Datei mit einem unbekannten Schlüssel **ganz** ab —
      der Lauf bricht nach null Sekunden ab, ohne ein Gate zu zeigen, und
      der Fehler bleibt stundenlang unentdeckt. Der Fehler kam zweimal
      vor: ein `with:` an einem Schritt ohne `uses:` und ein `schedule:` im
      Job.

      Die vierte Regel kam aus dem roten Fenster-Job: die Standard-Shell von
      GitHub ist auf Windows PowerShell, und PowerShell kennt die Variablen
      der Umgebung nicht als Variablen und führt keine Shell-Skripte des
      Projekts aus. Der Job auf Windows meldete daher Erfolg für ein Gate,
      das nie gelaufen war.

      Das Werkzeug `actionlint` findet beide Fehler und noch mehr. Es ist
      aber nicht auf jeder Maschine installiert, und ein Gate, das nur auf
      manchen Maschinen läuft, ist kein Gate. Diese vier Regeln sind ohne
      Werkzeug prüfbar, und sie sind die, die in diesem Projekt schon
      zugeschlagen haben.

EXAMPLE:
      python3 scripts/check-workflow.py
      python3 scripts/check-workflow.py --verbose

Exit code 0 means "the pipeline file is one that GitHub accepts", 1 means
"the file carries a defect that GitHub rejects".
"""

from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parent.parent
WORKFLOWS = REPO_ROOT / ".github" / "workflows"

# A step of a job.
STEP = re.compile(r"^(\s*)- name:\s*(.+)$")

# The keys of a job that GitHub knows.
JOB_KEYS = {
    "container",
    "continue-on-error",
    "defaults",
    "env",
    "environment",
    "if",
    "name",
    "needs",
    "outputs",
    "permissions",
    "runs-on",
    "secrets",
    "services",
    "steps",
    "strategy",
    "timeout-minutes",
    "uses",
    "with",
}

# The key of a matrix — in the list form and in the include form.
MATRIX_KEY = re.compile(r"^\s+- ([a-z_][a-z0-9_]*):")
MATRIX_LIST = re.compile(r"^\s+([a-z_][a-z0-9_]*):\s*\[")
MATRIX_INCLUDE = re.compile(r"^\s+([a-z_][a-z0-9_]*):\s*\S")

# The expression of a matrix.
MATRIX_USE = re.compile(r"matrix\.([a-z_][a-z0-9_]*)")


def pruefe_datei(pfad: Path) -> list[str]:
    """Return the failure messages of one workflow file.

    WHY: the file is read as lines and not as a structure, because the
          point of the check is the *shape* of the steps — and a line says
          more about the shape than a parsed object.
    """
    fehler: list[str] = []
    zeilen = pfad.read_text(encoding="utf-8").split("\n")

    # The steps of the current job.
    job = ""
    job_start = 0
    step_start = 0
    step_zeilen: list[str] = []
    schritt_zeilen: list[int] = []

    def step_pruefen() -> None:
        """Check the step that was collected."""
        if not step_zeilen:
            return
        hat_uses = any("uses:" in z for z in step_zeilen)
        hat_with = any(re.match(r"^\s*with:\s*$", z) for z in step_zeilen)
        if hat_with and not hat_uses:
            fehler.append(
                f"Zeile {step_start}: der Schritt {schritt_zeilen[0].strip()!r} "
                "hat einen 'with:'-Abschnitt, aber kein 'uses:' — GitHub "
                "lehnt so einen Schritt nicht ab, sondern die ganze Datei"
            )
        if hat_with and all(
            re.match(r"^\s*with:\s*$", z) or not z.strip() for z in step_zeilen[1:]
        ):
            fehler.append(
                f"Zeile {step_start}: der 'with:'-Abschnitt des Schritts ist leer"
            )

    for nummer, zeile in enumerate(zeilen, start=1):
        # The beginning of a job.
        job_match = re.match(r"^  ([a-z][a-z0-9_-]*):\s*$", zeile)
        if job_match and job_match.group(1) not in ("on", "env", "defaults"):
            step_pruefen()
            step_zeilen = []
            job = job_match.group(1)
            job_start = nummer
            continue

        # A key of the job that GitHub does not know.
        key_match = re.match(r"^    ([a-z][a-z0-9_-]*):\s*$", zeile)
        if key_match and job:
            step_pruefen()
            step_zeilen = []
            schluessel = key_match.group(1)
            if schluessel not in JOB_KEYS:
                fehler.append(
                    f"Zeile {nummer}: der Job {job!r} hat den Schlüssel "
                    f"{schluessel!r}, den GitHub im Job nicht kennt — die "
                    "ganze Datei wird abgelehnt"
                )
            continue

        # The beginning of a step.
        step_match = STEP.match(zeile)
        if step_match:
            step_pruefen()
            step_zeilen = [zeile]
            schritt_zeilen = [nummer]
            step_start = nummer
            continue

        if step_zeilen:
            if zeile.strip() and not zeile.startswith(" " * 6):
                # The next step begins.
                step_pruefen()
                step_zeilen = []
                continue
            step_zeilen.append(zeile)

    step_pruefen()

    # The keys of the matrix of every job.
    for name, (start, ende) in jobs_of(zeilen).items():
        matrix_keys = set()
        hat_matrix = False
        for nummer in range(start, ende + 1):
            zeile = zeilen[nummer - 1]
            if re.match(r"^\s+matrix:\s*$", zeile):
                hat_matrix = True
            if hat_matrix:
                for muster in (MATRIX_KEY, MATRIX_LIST, MATRIX_INCLUDE):
                    treffer = muster.match(zeile)
                    if treffer:
                        matrix_keys.add(treffer.group(1))
                        break
        verwendet = {
            treffer
            for nummer in range(start, ende + 1)
            for treffer in MATRIX_USE.findall(zeilen[nummer - 1])
        }
        if not hat_matrix and verwendet:
            fehler.append(
                f"Zeile {start}: der Job {name!r} benutzt die Matrix "
                f"({', '.join(sorted(verwendet))}), hat aber keine"
            )
        fehlende = verwendet - matrix_keys
        if fehlende:
            fehler.append(
                f"Zeile {start}: der Job {name!r} benutzt die Schlüssel "
                f"{', '.join(sorted(fehlende))}, die seine Matrix nicht hat"
            )

    # Die Shell jedes Jobs mit Schritten.
    #
    # WHY: GitHub benutzt auf Windows PowerShell als Standard-Shell, und
    #       PowerShell kennt die Variablen der Umgebung nicht als Variablen
    #       und fuehrt die Shell-Skripte des Projekts nicht aus. Ein Job, der
    #       seine Shell nicht nennt, laeuft dort mit einer anderen Sprache
    #       als der, in der er geschrieben ist — und der Job meldet den
    #       Erfolg eines Gates, das nie gelaufen ist. Jeder Job nennt die
    #       Shell, und die Shell des Projekts ist bash.
    for name, (start, ende) in jobs_of(zeilen).items():
        block = zeilen[start - 1 : ende]
        hat_run = any(re.match(r"^        run:", z) for z in block)
        if not hat_run:
            continue
        shell = shell_of_job(zeilen, start, ende)
        if not shell:
            fehler.append(
                f"Zeile {start}: der Job {name!r} nennt die Shell nicht "
                "(defaults.run.shell) — auf Windows ist die Standard-Shell "
                "PowerShell, und die Schritte des Jobs laufen dann nicht so, "
                "wie sie geschrieben sind"
            )
        elif shell != "bash":
            fehler.append(
                f"Zeile {start}: der Job {name!r} nennt die Shell {shell!r} — "
                "das Projekt schreibt seine Schritte in bash"
            )

    return fehler


def jobs_of(zeilen: list[str]) -> dict[str, tuple[int, int]]:
    """Return the first and the last line of every job."""
    jobs: dict[str, tuple[int, int]] = {}
    aktuell = ""
    start = 0
    for nummer, zeile in enumerate(zeilen, start=1):
        treffer = re.match(r"^  ([a-z][a-z0-9_-]*):\s*$", zeile)
        if treffer and treffer.group(1) not in ("on", "env", "defaults"):
            if aktuell:
                jobs[aktuell] = (start, nummer - 1)
            aktuell = treffer.group(1)
            start = nummer
    if aktuell:
        jobs[aktuell] = (start, len(zeilen))
    return jobs


def shell_of_job(zeilen: list[str], start: int, ende: int) -> str:
    """Return the shell that the job names in its own defaults.

    WHY: the job may name its shell in the block "defaults". The block is
          searched inside the job, and only there — a step that names a
          shell of its own says nothing about the shell of the job.
    """
    block = zeilen[start - 1 : ende]
    for index, zeile in enumerate(block):
        if re.match(r"^    defaults:\s*$", zeile):
            for folge in block[index + 1 : index + 8]:
                treffer = re.match(r"^        shell:\s*(\S+)\s*$", folge)
                if treffer:
                    return treffer.group(1)
                if folge.strip() and not folge.startswith(" " * 6):
                    break
            return ""
    return ""


def main() -> int:
    """Run the check and report the result."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--verbose",
        action="store_true",
        help="name every file that was read",
    )
    arguments = parser.parse_args()

    if not WORKFLOWS.is_dir():
        print(f"RESULT: PASS — no workflow directory at {WORKFLOWS}.")
        return 0

    dateien = sorted(WORKFLOWS.glob("*.yml")) + sorted(WORKFLOWS.glob("*.yaml"))
    alle_fehler: list[str] = []
    for pfad in dateien:
        fehler = pruefe_datei(pfad)
        alle_fehler += fehler
        if arguments.verbose:
            print(f"  {pfad.name} — {len(fehler)} findings")

    print(f"Workflow files read : {len(dateien)}")
    print(f"Findings            : {len(alle_fehler)}")

    if alle_fehler:
        for fehler in alle_fehler:
            print(f"  FEHLER: {fehler}")
        print(
            "RESULT: FAIL — the pipeline file carries a defect: one that "
            "GitHub rejects, or one that lets a job run in a shell it was "
            "not written for.",
            file=sys.stderr,
        )
        return 1

    print(
        "RESULT: PASS — the pipeline file is one that GitHub accepts, and "
        "every job names the shell of its steps."
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
