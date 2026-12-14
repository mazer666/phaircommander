#!/usr/bin/env python3
"""Prueft, dass die Architekturdokumentation den Workspace beschreibt.

WHAT: liest die Manifeste des Workspace und das Dokument
      `docs/ARCHITECTURE.md` und prueft drei Regeln:
      - jedes Paket des Workspace wird im Dokument genannt,
      - jeder Name der Form "phaircommander-..." im Dokument ist ein Paket
        des Workspace,
      - jede Abhaengigkeit zwischen zwei Paketen des Workspace steht in
        einer Zeile der Modultabelle.
WHY:  NFR-17c verlangt, dass jedes Crate des Workspace in mindestens einem
      Diagramm des Dokuments vorkommt und dass jede Beziehung der
      Manifeste in einem Diagramm vorkommt.

      Ein Dokument, das die Wirklichkeit nicht mehr beschreibt, ist eine
      Landkarte von einem Land, das es nicht mehr gibt. Der Umbau des
      Projekts hat genau das gezeigt: nach der Umbenennung stand in den
      Diagrammen der alte Name, und niemand merkte es, weil kein Gate die
      beiden Seiten verglich.

      Die dritte Regel ist die Regel, die Arbeit kostet: die Modultabelle
      des Dokuments nennt fuer jedes Modul, welche Crates es benutzen
      darf — und das Gate prueft das gegen die Manifeste.

BEISPIEL:
      python3 scripts/check-architecture-diagram.py
      python3 scripts/check-architecture-diagram.py --verbose

Rueckgabewert 0 means "the document describes the workspace", 1 means "it does
not" — every one of the differences is named.
"""

from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parent.parent
DOKUMENT = REPO_ROOT / "docs" / "ARCHITECTURE.md"

# Die Wurzeln, in denen die Pakete des Workspace liegen.
WURZELN = ("crates", "platform", "apps")
# Die Pakete, die direkt im Wurzelverzeichnis liegen.
WURZELPAKETE = ("tests", "xtask")

# Der Name eines Pakets des Projekts.
PAKETNAME = re.compile(r"\bphaircommander-[a-z0-9-]+\b")


def pakete_des_workspace() -> dict[str, Path]:
    """Return the name and the manifest of every package of the workspace."""
    pakete: dict[str, Path] = {}
    for wurzel in WURZELN:
        basis = REPO_ROOT / wurzel
        if not basis.is_dir():
            continue
        for manifest in sorted(basis.glob("*/Cargo.toml")):
            pakete[paketname(manifest)] = manifest
    for wurzel in WURZELPAKETE:
        manifest = REPO_ROOT / wurzel / "Cargo.toml"
        if manifest.is_file():
            pakete[paketname(manifest)] = manifest
    return pakete


def paketname(manifest: Path) -> str:
    """Return the name of the package of one manifest."""
    text = manifest.read_text(encoding="utf-8")
    treffer = re.search(r'^name\s*=\s*"([^"]+)"', text, re.MULTILINE)
    if not treffer:
        raise SystemExit(f"the manifest {manifest} names no package")
    return treffer.group(1)


def abhaengigkeiten(pakete: dict[str, Path]) -> dict[str, set[str]]:
    """Return the packages that every package depends on.

    WHY: a path dependency is the only dependency that says something about
          the shape of the workspace. A dependency from the registry says
          nothing about the drawing of the document.
    """
    namen = {manifest.parent.resolve(): name for name, manifest in pakete.items()}
    graph: dict[str, set[str]] = {}
    for name, manifest in pakete.items():
        text = manifest.read_text(encoding="utf-8")
        ziele: set[str] = set()
        for pfad in re.findall(r'path\s*=\s*"([^"]+)"', text):
            if pfad.endswith(".rs"):
                continue
            ziel = (manifest.parent / pfad).resolve()
            if ziel in namen:
                ziele.add(namen[ziel])
        graph[name] = ziele
    return graph


def zeilen_der_tabelle(text: str) -> list[tuple[set[str], set[str]]]:
    """Return the crate of every row of the module table and the names of the row.

    WHY: the table of the modules is the place where the document says
          which crate may use which. The relation belongs to the row of the
          crate that uses the other one — a row that names two crates
          somewhere else in the document says nothing about the relation.
    """
    zeilen: list[tuple[set[str], set[str]]] = []
    for zeile in text.split("\n"):
        if not zeile.startswith("|"):
            continue
        zellen = [zelle.strip() for zelle in zeile.split("|")]
        if len(zellen) < 4:
            continue
        # Die zweite Spalte nennt das Crate der Zeile.
        crate = set(PAKETNAME.findall(zellen[2]))
        if not crate:
            continue
        zeilen.append((crate, set(PAKETNAME.findall(zeile))))
    return zeilen


def main() -> int:
    """Run the check and report the result."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--verbose",
        action="store_true",
        help="name every package that was read",
    )
    arguments = parser.parse_args()

    if not DOKUMENT.is_file():
        print(f"FEHLER: {DOKUMENT} fehlt", file=sys.stderr)
        return 1

    text = DOKUMENT.read_text(encoding="utf-8")
    pakete = pakete_des_workspace()
    fehler: list[str] = []

    # Regel 1: jedes Paket des Workspace wird im Dokument genannt.
    for name in sorted(pakete):
        if name not in text:
            fehler.append(f"{name} appears in no diagram of the document")
        elif arguments.verbose:
            print(f"  {name}")

    # Regel 2: jeder Name des Projekts im Dokument ist ein Paket.
    for name in sorted(set(PAKETNAME.findall(text))):
        if name not in pakete:
            fehler.append(f"the document names {name}, which is no package")

    # Regel 3: jede Abhaengigkeit steht in einer Zeile der Modultabelle.
    zeilen = zeilen_der_tabelle(text)
    for quelle, ziele in sorted(abhaengigkeiten(pakete).items()):
        for ziel in sorted(ziele):
            if ziel == quelle:
                continue
            if not any(
                quelle in crate and ziel in alle_namen
                for crate, alle_namen in zeilen
            ):
                fehler.append(
                    f"the relation {quelle} -> {ziel} of the manifests stands "
                    "in no row of the module table"
                )

    print(f"Packages of the workspace : {len(pakete)}")
    print(f"Rows of the module table  : {len(zeilen)}")
    print(f"Findings                 : {len(fehler)}")
    print()

    if fehler:
        for zeile in fehler:
            print(f"  FEHLER: {zeile}")
        print(
            "RESULT: FAIL — the document does not describe the workspace.",
            file=sys.stderr,
        )
        return 1

    print(
        "RESULT: PASS — the document names every package of the workspace and "
        "every relation of the manifests."
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
