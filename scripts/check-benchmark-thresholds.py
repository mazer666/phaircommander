#!/usr/bin/env python3
"""Prueft, dass jeder Benchmark des Projekts eine Schwelle haelt.

WHAT: liest jeden Benchmark des Workspace und prueft, dass er eine
      Schwelle nennt (eine Konstante, deren Name eine Grenze sagt) und
      dass er die Messung gegen diese Schwelle prueft (ein "assert!",
      das den Namen der Schwelle nennt).
WHY:  Ein Benchmark, der nur eine Zahl druckt, haelt kein Gate. Er
      sagt, was gemessen wurde, aber nicht, ob das Ergebnis zaehlt —
      und ein Ergebnis, das nicht zaehlt, wird nicht behoben. Die
      Benchmarks des Projekts sind Gates: sie stehen in dem Job der
      Leistung der Pipeline, und sie muessen bei einem Wert, der zu
      schlecht ist, rot werden.

      Das Gate prueft die Form, nicht den Wert: den Zahlenwert einer
      Schwelle kann nur der Benchmark selbst messen, und der
      Benchmark beweist seine Schärfe im negativen Test der Gates.

BEISPIEL:
      python3 scripts/check-benchmark-thresholds.py
      python3 scripts/check-benchmark-thresholds.py --verbose

Rueckgabewert 0 means "every benchmark holds a threshold and checks the
measurement against it", 1 means "a benchmark only prints a number".
"""

from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parent.parent

# Die Woerter, mit denen ein Name sagt, dass eine Konstante eine Grenze
# ist.
#
# WHY: der Name der Konstante ist das, was ein Leser sieht, und er
#       muss die Grenze benennen. Diese Woerter tun das in den
#       Benchmarks des Projekts, und ein neues Wort gehoert in diese
#       Liste, damit das Gate die Form weiter beschreibt.
WORT_GRENZE = ("THRESHOLD", "LIMIT", "LONGEST", "ALLOWED", "MAXIMUM")

# Das Muster einer Schwelle: eine Konstante, deren Name eine Grenze sagt.
SCHWELLE = re.compile(
    r"^\s*const\s+([A-Z0-9_]+)\s*:", re.MULTILINE
)

# Das Muster einer Pruefung: ein "assert!" und sein Text.
PRUEFUNG = re.compile(r"assert!\s*\((.*?)\)\s*;", re.DOTALL)


def benchmarks() -> list[Path]:
    """Return the benchmark files of the project.

    WHY: a benchmark is a file that a manifest names as one. The
          manifests are the truth about what runs, and the files are
          found through them.
    """
    gefunden: list[Path] = []
    for manifest in sorted(REPO_ROOT.rglob("Cargo.toml")):
        if "target" in manifest.parts:
            continue
        text = manifest.read_text(encoding="utf-8")
        for block in text.split("[[bench]]")[1:]:
            pfad = re.search(r'^path\s*=\s*"([^"]+)"', block, re.MULTILINE)
            if not pfad:
                continue
            datei = (manifest.parent / pfad.group(1)).resolve()
            if datei.is_file():
                gefunden.append(datei)
    return sorted(set(gefunden))


def pruefe(datei: Path) -> list[str]:
    """Return the defects of one benchmark.

    WHY: the threshold and the check are two things: a benchmark can
          name a limit and never compare the measurement against it,
          and it can compare against a limit that it does not name.
          Both are a benchmark that only prints a number.
    """
    text = datei.read_text(encoding="utf-8")
    fehler: list[str] = []

    grenzen = [
        name
        for name in SCHWELLE.findall(text)
        if any(wort in name for wort in WORT_GRENZE)
    ]
    if not grenzen:
        fehler.append("the benchmark names no threshold")
        return fehler

    pruefungen = " ".join(PRUEFUNG.findall(text))
    if not pruefungen:
        fehler.append("the benchmark checks no measurement")
        return fehler

    if not any(grenze in pruefungen for grenze in grenzen):
        fehler.append(
            "the benchmark checks no measurement against the threshold "
            "(" + ", ".join(grenzen) + ")"
        )
    return fehler


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--verbose", action="store_true", help="name every benchmark")
    args = parser.parse_args()

    dateien = benchmarks()
    if not dateien:
        print("FEHLER: no benchmark of the project was found")
        return 1

    fehler = 0
    for datei in dateien:
        mangel = pruefe(datei)
        relativ = datei.relative_to(REPO_ROOT)
        if mangel:
            fehler += 1
            print(f"FEHLER: {relativ}: {'; '.join(mangel)}")
        elif args.verbose:
            print(f"OK     {relativ}")

    print()
    print(f"Benchmarks read        : {len(dateien)}")
    print(f"Thresholds held       : {len(dateien) - fehler}")
    if fehler:
        print()
        print(f"RESULT: FAIL — {fehler} of {len(dateien)} benchmarks only print a number.")
        return 1
    print("RESULT: PASS — every benchmark holds a threshold and checks the measurement.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
