#!/usr/bin/env python3
"""Prüft die Lizenz des Projekts und die Ausnahme für den App Store.

WHAT: reads every manifest of the workspace and checks that it declares the
      same licence, that the licence files lie in the root of the
      repository, that the additional permission of section 7 of the AGPL
      is written down, and that the readme names the projects we took from.
WHY: the decision to stand under the AGPL with the additional permission
      for the Apple App Store stands in ADR-0007. A decision that lives in a
      document alone drifts: a crate that keeps the old licence field, a
      licence file that goes missing or a readme that forgets the thanks are
      all failures that nobody notices until a lawyer does.

EXAMPLE:
      python3 scripts/check-licence.py
      python3 scripts/check-licence.py --verbose

Exit code 0 means "the licence of the project is the one that ADR-0007
decides", 1 means "it is not".
"""

from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parent.parent

# The licence that ADR-0007 decides.
LICENCE = "AGPL-3.0-or-later"

# The manifests of the workspace.
MANIFESTS = sorted(REPO_ROOT.glob("crates/*/Cargo.toml")) + sorted(
    REPO_ROOT.glob("apps/*/Cargo.toml")
) + sorted(REPO_ROOT.glob("platform/*/Cargo.toml")) + [
    REPO_ROOT / "Cargo.toml",
    REPO_ROOT / "tests" / "Cargo.toml",
    REPO_ROOT / "xtask" / "Cargo.toml",
    # WHY: the package of the fuzzer is not a member of the workspace,
    #       but it carries the same licence — and a licence that is not
    #       the same everywhere is a licence that is wrong somewhere.
    REPO_ROOT / "fuzz" / "Cargo.toml",
]

# The licence field of a manifest.
FELD = re.compile(r'^\s*license\s*=\s*"([^"]+)"', re.MULTILINE)

# The additional permission of section 7.
AUSNAHME = "LICENSE-APP-STORE-EXCEPTION.md"


def main() -> int:
    """Run the check and report the result."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--verbose",
        action="store_true",
        help="name every manifest that was read",
    )
    arguments = parser.parse_args()

    fehler: list[str] = []
    geprueft = 0

    for manifest in MANIFESTS:
        if not manifest.is_file():
            continue
        geprueft += 1
        text = manifest.read_text(encoding="utf-8")
        feld = FELD.search(text)
        if feld is None:
            # WHY: a manifest without a licence field inherits the one of
            #       the workspace — that is the rule of the workspace.
            if "license.workspace = true" not in text:
                fehler.append(
                    f"{manifest.relative_to(REPO_ROOT)}: the manifest names "
                    "neither a licence nor the one of the workspace"
                )
            continue
        if feld.group(1) != LICENCE:
            fehler.append(
                f"{manifest.relative_to(REPO_ROOT)}: the licence is "
                f"{feld.group(1)!r} and ADR-0007 decides {LICENCE!r}"
            )
        if arguments.verbose:
            print(f"  {manifest.relative_to(REPO_ROOT)}: {feld.group(1)}")

    # Die Lizenzdateien.
    for datei in ["LICENSE", AUSNAHME]:
        if not (REPO_ROOT / datei).is_file():
            fehler.append(f"{datei} is missing in the root of the repository")
    for datei in ["LICENSE-MIT", "LICENSE-APACHE"]:
        if (REPO_ROOT / datei).is_file():
            fehler.append(
                f"{datei} still lies in the root — the promise it carries is "
                "not the promise of the project any more"
            )

    # Die Ausnahme nennt die Rechte, die sie gibt.
    ausnahme = REPO_ROOT / AUSNAHME
    if ausnahme.is_file():
        text = ausnahme.read_text(encoding="utf-8")
        for wort in ["section 7", "Apple App Store", "AGPL"]:
            if wort not in text:
                fehler.append(
                    f"{AUSNAHME} does not mention {wort!r} — the permission has "
                    "to name the right it grants"
                )

    # Die SPDX-Kopfzeilen der Quellen.
    #
    # WHY: the licence of a file stands in its first line, so that a file
    #       that travels on its own carries it. The header is the place
    #       where the promise of the project is made visible, and the gate
    #       watches that every file makes it.
    quellen = 0
    for wurzel in ("crates", "apps", "platform", "tests", "xtask", "fuzz"):
        basis = REPO_ROOT / wurzel
        if not basis.is_dir():
            continue
        for datei in sorted(basis.rglob("*.rs")):
            if "target" in datei.parts:
                continue
            quellen += 1
            erste = datei.read_text(encoding="utf-8").split("\n", 1)[0]
            if "SPDX-License-Identifier" not in erste:
                fehler.append(
                    f"{datei.relative_to(REPO_ROOT)}: the first line does not "
                    "name the licence of the file"
                )

    # Die Danksagung in der Readme.
    readme = REPO_ROOT / "README.md"
    if readme.is_file():
        text = readme.read_text(encoding="utf-8")
        for name in ["Arke", "Koimsurai"]:
            if name not in text:
                fehler.append(
                    f"README.md does not name {name!r} — what we take from "
                    "another project is named openly"
                )

    print(f"Manifests read       : {geprueft}")
    print(f"Sources with a header: {quellen}")
    print(f"Findings             : {len(fehler)}")

    if fehler:
        for zeile in fehler:
            print(f"  FEHLER: {zeile}")
        print(
            "RESULT: FAIL — the licence of the project is not the one that "
            "ADR-0007 decides.",
            file=sys.stderr,
        )
        return 1

    print("RESULT: PASS — the licence of the project is the one of ADR-0007.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
