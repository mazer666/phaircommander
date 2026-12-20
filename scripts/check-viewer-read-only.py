#!/usr/bin/env python3
"""Prueft, dass der Viewer nichts auf die Platte schreibt.

WHAT: liest jede Quelldatei der Crate `crates/phaircommander-viewer` und
      sucht dort nach einem Schreibpfad: `fs::write`, `std::fs::write`,
      `File::create`, `OpenOptions` und nach den Funktionen `fn write`
      und `fn save`. Der Inhalt der Testmodule (`#[cfg(test)]`) wird nicht
      gezaehlt — dort schreiben die Tests ihre Dateien fuer die Pruefung.
WHY:  FR-59 verlangt, dass der Viewer nur liest. Ein Viewer, der schreibt,
      waere ein Programm, das dem Benutzer eine Datei veraendert, ohne dass
      er es verlangt hat. Der Dialog des Viewers hat keine Taste zum
      Speichern, und die Formate bieten einen Lesevorgang und nichts
      weiteres.

      Die Regel war nicht pruefbar, weil der Viewer erst mit M1 kam und
      niemand nach einem Schreibpfad gesucht hat. Ein Gate, das den Viewer
      von heute an begleitet, sagt jedem, der eines Tages eine Schreibe-
      operation einbaut, dass die Frage schon gestellt ist.

BEISPIEL:
      python3 scripts/check-viewer-read-only.py

Rueckgabewert 0 means "the viewer writes nothing", 1 means "it writes
something" — every one of the findings is named with its file and its line.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parent.parent
VIEWER = REPO_ROOT / "crates" / "phaircommander-viewer"

# Die Muster, die einen Schreibpfad verraten.
MUSTER = (
    re.compile(r"\bfs::write\b"),
    re.compile(r"\bstd::fs::write\b"),
    re.compile(r"\bFile::create\b"),
    re.compile(r"\bOpenOptions\b"),
    re.compile(r"\bfn write\b"),
    re.compile(r"\bfn save\b"),
)

# Das Merkmal, das ein Testmodul eroeffnet.
TESTMODUL = re.compile(r"#\[\s*cfg\(\s*test\s*\)\s*\]")


def produktionszeilen(datei: Path):
    """Return the lines of a file that are not inside a test module.

    WHAT: reads the file and yields every line with its number, except the
          lines that lie inside a module marked with `#[cfg(test)]`. The
          tests of the crate write their files there, and a file of the
          product does not.
    """
    tiefe = 0
    im_test = False
    testtiefe = 0
    offen = False
    for nummer, zeile in enumerate(datei.read_text(encoding="utf-8").split("\n"), 1):
        if not im_test and TESTMODUL.search(zeile):
            # Das Testmodul beginnt mit der Zeile nach dem Merkmal, und
            # zwischen beiden darf ein Kommentar stehen.
            im_test = True
            offen = False
            testtiefe = tiefe
            continue
        if im_test:
            tiefe += zeile.count("{") - zeile.count("}")
            if not offen:
                # Die Klammer des Testmoduls ist noch nicht offen.
                if tiefe > testtiefe:
                    offen = True
                continue
            if tiefe <= testtiefe:
                im_test = False
            continue
        tiefe += zeile.count("{") - zeile.count("}")
        yield nummer, zeile


def main() -> int:
    """Read the viewer and report every write path."""
    quellen = sorted(VIEWER.rglob("*.rs")) if VIEWER.is_dir() else []
    befunde = []
    gelesen = 0

    for datei in quellen:
        if "tests" in datei.parts:
            # Die Dateien der Integrationstests sind keine Produktion.
            continue
        gelesen += 1
        for nummer, zeile in produktionszeilen(datei):
            for muster in MUSTER:
                if muster.search(zeile):
                    befunde.append(
                        f"{datei.relative_to(REPO_ROOT)}:{nummer}  {zeile.strip()}"
                    )
                    break

    print(f"Dateien gelesen : {gelesen}")
    print(f"Schreibpfade   : {len(befunde)}")

    if befunde:
        print()
        for befund in befunde:
            print(f"  BEFUND: {befund}")
        print(
            "RESULT: FAIL — the viewer writes something.",
            file=sys.stderr,
        )
        return 1

    print("RESULT: PASS — the viewer reads and writes nothing.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
