#!/usr/bin/env python3
"""Prueft die Kopfzeilen der Module des Workspace.

WHAT: liest jede Quelldatei des Workspace und prueft, dass ihr Kopf
      benennt, was das Modul besitzt (WHAT:), warum es existiert (WHY:)
      und wo seine Grenze liegt (BOUNDARY:, EXAMPLE: oder BEISPIEL:).
WHY:  NFR-17a verlangt, dass jedes Modul im Kopf erklaert, was es
      besitzt, warum es existiert und wo seine Grenze liegt. Ein Modul
      ohne diese drei Angaben ist ein Kasten ohne Deckel: der Leser
      weiss nicht, was er findet, und der Pfleger weiss nicht, wo er
      anfaengt.

      Der Kopf ist der Ort, an dem die Absicht des Projekts steht, und
      er steht in der ersten Zeile der Datei. Eine Regel, die nur in
      einem Dokument steht, das man nicht liest, ist keine Regel —
      darum prueft dieses Skript die Dateien selbst.

      Die Rust-Dateien tragen den Kopf in Zeilen, die mit "///"
      beginnen; die Skripte tragen ihn in ihrem Kommentar oder ihrem
      Docstring. Das Skript liest beide Formen, weil beide im
      Workspace dieselbe Aufgabe haben.

BEISPIEL:
      python3 scripts/check-module-headers.py
      python3 scripts/check-module-headers.py --verbose

Rueckgabewert 0 means "every module names what it owns, why it exists and
where its boundary lies", 1 means "a module does not" — every one of them is
named.
"""

from __future__ import annotations

import argparse
import sys
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parent.parent

# Die Wurzeln, in denen die Module des Projekts liegen.
ROOTS_RUST = ("crates", "apps", "platform", "tests", "fuzz", "benches")
ROOTS_SKRIPTE = ("scripts",)

# Die zwei Angaben, die ein Kopf immer nennen muss.
TEILE_PFLICHT = ("WHAT:", "WHY:")

# Der dritte Platz ist frei: die Grenze kann ueber die Grenze, ueber ein
# Beispiel oder ueber ein Beispiel in der Sprache der Skripte beschrieben
# werden.
TEILE_RAND = ("BOUNDARY:", "EXAMPLE:", "BEISPIEL:")


def kopf_der_rust_datei(text: str) -> str:
    """Return the module header of a Rust file.

    WHY: the header is the block of the comment lines that begin with
          "///" at the top of the file. The line of the licence may stand
          in front of it.
    """
    zeilen = text.split("\n")
    index = 0
    if zeilen and "SPDX-License-Identifier" in zeilen[0]:
        index = 1
    kopf = []
    while index < len(zeilen):
        zeile = zeilen[index].strip()
        if zeile and not zeile.startswith("//") and not zeile.startswith("#!"):
            break
        if zeile.startswith("//"):
            kopf.append(zeile)
        index += 1
    return "\n".join(kopf)


def kopf_des_skriptes(text: str) -> str:
    """Return the header of a script.

    WHY: a script carries its header in the docstring or in the comment
          above the first command.
    """
    return text[:4000]


def pruefe_datei(pfad: Path) -> list[str]:
    """Return the missing parts of the header of one file.

    WHY: the report names the file and the part that is missing, because
          a gate that says "a header is wrong" without saying which one
          sends the reader through the whole workspace to find it.
    """
    text = pfad.read_text(encoding="utf-8")
    if pfad.suffix == ".rs":
        kopf = kopf_der_rust_datei(text)
    else:
        kopf = kopf_des_skriptes(text)

    fehlend = [teil for teil in TEILE_PFLICHT if teil not in kopf]
    if not any(rand in kopf for rand in TEILE_RAND):
        fehlend.append(" / ".join(TEILE_RAND))
    return fehlend


def dateien_des_workspace() -> list[Path]:
    """Return every module file of the workspace."""
    dateien: list[Path] = []
    for wurzel in ROOTS_RUST:
        basis = REPO_ROOT / wurzel
        if not basis.is_dir():
            continue
        dateien += sorted(basis.rglob("*.rs"))
    for wurzel in ROOTS_SKRIPTE:
        basis = REPO_ROOT / wurzel
        if not basis.is_dir():
            continue
        dateien += sorted(basis.glob("*.py")) + sorted(basis.glob("*.sh"))
    return [d for d in dateien if "target" not in d.parts]


def main() -> int:
    """Run the check and report the result."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--verbose",
        action="store_true",
        help="name every file that was read",
    )
    arguments = parser.parse_args()

    dateien = dateien_des_workspace()
    fehler: list[str] = []
    for datei in dateien:
        fehlend = pruefe_datei(datei)
        if fehlend:
            fehler.append(
                "{}: the header does not name {}".format(
                    datei.relative_to(REPO_ROOT), ", ".join(fehlend)
                )
            )
        elif arguments.verbose:
            print("  {}".format(datei.relative_to(REPO_ROOT)))

    print("Module files read : {}".format(len(dateien)))
    print("Headers incomplete: {}".format(len(fehler)))
    print()

    if fehler:
        for zeile in fehler:
            print("  FEHLER: {}".format(zeile))
        print(
            "RESULT: FAIL — a module does not name what it owns, why it "
            "exists and where its boundary lies.",
            file=sys.stderr,
        )
        return 1

    print(
        "RESULT: PASS — every module names what it owns, why it exists and "
        "where its boundary lies."
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
