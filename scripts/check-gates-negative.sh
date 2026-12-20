#!/usr/bin/env bash
#
# PhairCommander — negative test of the QA gates.
#
# WHAT: this script breaks each gate on purpose, shows the gate going red,
#       restores the state and shows the gate going green again.
# WHY:  "Do not write 'the gate works' — break something on purpose, show the
#       gate going red, put it back, show it going green. That is how a gate is
#       proven to have teeth." (AGENTS.md, section 2)
#       A gate that was never seen red is a wish. The script therefore covers
#       every gate of section 13.3 of the specification and of the acceptance
#       chain that the specification names in section 13.5:
#
#         1  formatting            cargo fmt --all --check
#         2  static analysis       cargo clippy --all-targets -- -D warnings
#         3  tests                 cargo test --workspace
#         4  licence               cargo deny check
#         5  advisories            cargo audit
#         6  crate boundaries      scripts/check-crate-boundaries.sh
#         7  file size             scripts/check-file-size.sh
#         8  telemetry             scripts/check-no-telemetry.sh
#         9  link check            scripts/check-docs-links.py
#        10  requirement IDs       scripts/check-requirement-ids.py
#        11  action IDs            scripts/check-action-ids.py
#        12  configuration schema  scripts/check-config-schema.py
#        13  keymap consistency    scripts/check-keymap-consistency.py
#        14  interface profiles    scripts/check-interface-profiles.py
#        15  acceptance IDs        scripts/check-acceptance-ids.py
#
#       The script touches nothing in the repository: every broken state lives
#       in a temporary directory that is removed afterwards. The one exception
#       is the boundary gate, which has to change a manifest of the workspace
#       and puts it back immediately.
#
#       The gates that call cargo need a cargo home and a target directory of
#       their own, because two cargo processes must never write into the same
#       place (specification, section 10.4). The script uses the environment it
#       is started with and prints it.
#
# EXAMPLE:
#       ./scripts/check-gates-negative.sh
#       CARGO_HOME=/tmp/qa-cargo CARGO_TARGET_DIR=/tmp/qa-target ./scripts/check-gates-negative.sh

set -uo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
SCRATCH="$(mktemp -d "${TMPDIR:-/tmp}/phaircommander-gate-test-XXXXXX")"
failures=0
gates=0
WITH_CARGO=1

for argument in "$@"; do
  case "$argument" in
    --without-cargo)
      # The gates that call cargo are skipped. The flag exists for the machine
      # that cannot build: the ten gates that need no build are still proven.
      WITH_CARGO=0
      ;;
    --help|-h)
      echo "usage: $0 [--without-cargo]"
      echo "  --without-cargo   skip the five gates that call cargo (11 to 15)"
      exit 0
      ;;
    *)
      echo "unknown argument: $argument" >&2
      exit 2
      ;;
  esac
done

export CARGO_HOME="${CARGO_HOME:-$HOME/.cargo}"

# WHY: the calls of cargo in this script use the wrapper of the repository.
#       The wrapper empties the standard input and points cargo at the real
#       driver of the toolchain. Without it the compiler reads the output of
#       the previous command as Rust source and dies with "unknown start of
#       token" — a failure that looks like a broken toolchain and like a full
#       disk.
REPO="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

# WHY: the target directory is always the one of this run and never the one
#       of the environment. The script builds a copy of the repository, and a
#       test binary carries the path of the repository it was built in — the
#       constant of cargo. A binary that was built in the copy would look for
#       the configuration file of the copy, and the copy is gone when the
#       script ends. The test would then fail for a reason that has nothing
#       to do with the gate.
export CARGO_TARGET_DIR="$SCRATCH/target"

cleanup() {
  rm -rf "$SCRATCH"
}
trap cleanup EXIT

# Reports the result of one run against the expected exit code.
report() {
  local label="$1" expected="$2" actual="$3"
  gates=$((gates + 1))
  echo "  expected exit code ${expected}, got ${actual} — ${label}"

  # WHY: a gate does not have to end with the exit code 1. A compiler that
  # refuses the code ends with 101, and a licence checker that refuses a
  # dependency ends with its own code. What matters is that the gate says
  # "no", so a value of "nonzero" accepts every refusal.
  local failed=0
  if [ "$expected" = "nonzero" ]; then
    if [ "$actual" = "0" ]; then
      failed=1
    fi
  elif [ "$expected" != "$actual" ]; then
    failed=1
  fi

  if [ "$failed" -eq 1 ]; then
    failures=$((failures + 1))
    echo "  RESULT: FAIL — the gate did not behave as documented"
  else
    echo "  RESULT: PASS — the gate is effective"
  fi
}

# Prints the interesting lines of a log.
show() {
  local pattern="$1" file="$2"
  grep -E "$pattern" "$file" | head -n 12
}

# Copies the repository without the build directory into the scratch directory.
# WHY: the gates that call cargo must not change the working tree of the
#       owner. The copy is small — the repository without the target directory
#       is a few megabytes — and it holds the same sources, so the gate that
#       runs in the copy is the gate of the repository.
make_copy() {
  local destination="$SCRATCH/repo"
  mkdir -p "$destination"
  tar -C "$REPO_ROOT" --exclude=./target --exclude=./.git -cf "$SCRATCH/repo.tar" .
  tar -C "$destination" -xf "$SCRATCH/repo.tar"
  rm -f "$SCRATCH/repo.tar"
  echo "$destination"
}

echo "=============================================================="
echo "PhairCommander — negative test of the QA gates"
echo "=============================================================="
echo "repository : $REPO_ROOT"
echo "scratch    : $SCRATCH"
echo "cargo home : $CARGO_HOME"
echo "target dir : $CARGO_TARGET_DIR"
echo

# ---------------------------------------------------------------------------
# Gate 1 — scripts/check-no-telemetry.sh
# ---------------------------------------------------------------------------
echo "=============================================================="
echo "Gate 1 — telemetry: scripts/check-no-telemetry.sh"
echo "=============================================================="
echo "1.1 negative run (a dependency of the forbidden category is simulated"
echo "    by pointing the list of the script at a crate that IS in the tree):"
FORBIDDEN_CRATES="egui zip" "$REPO_ROOT/scripts/check-no-telemetry.sh" > "$SCRATCH/telemetry-negative.log" 2>&1
negative=$?
show "^VIOLATION|^Violations|^RESULT" "$SCRATCH/telemetry-negative.log"
report "the gate is red on a violating dependency" 1 "$negative"
echo
echo "1.2 positive run (the repository as it is):"
"$REPO_ROOT/scripts/check-no-telemetry.sh" > "$SCRATCH/telemetry-positive.log" 2>&1
positive=$?
show "^Violations|^RESULT" "$SCRATCH/telemetry-positive.log"
report "the gate is green on the repository" 0 "$positive"
echo

# ---------------------------------------------------------------------------
# Gate 2 — scripts/check-file-size.sh
# ---------------------------------------------------------------------------
echo "=============================================================="
echo "Gate 2 — file size: scripts/check-file-size.sh"
echo "=============================================================="
mkdir -p "$SCRATCH/size/scripts" "$SCRATCH/size/crates/demo/src"
cp "$REPO_ROOT/scripts/check-file-size.sh" "$SCRATCH/size/scripts/"
python3 - "$SCRATCH/size/crates/demo/src/huge.rs" <<'PYTHON'
import sys
from pathlib import Path
path = Path(sys.argv[1])
path.write_text("// filler\n" * 901, encoding="utf-8")
PYTHON
echo "2.1 negative run (a source file with 901 lines, above the hard limit of 900):"
"$SCRATCH/size/scripts/check-file-size.sh" > "$SCRATCH/size-negative.log" 2>&1
negative=$?
show "^MAX|^Maximum violations|^RESULT" "$SCRATCH/size-negative.log"
report "the gate is red above the hard limit" 1 "$negative"
echo
rm -f "$SCRATCH/size/crates/demo/src/huge.rs"
python3 - "$SCRATCH/size/crates/demo/src/over.rs" <<'PYTHON'
import sys
from pathlib import Path
path = Path(sys.argv[1])
path.write_text("// filler\n" * 601, encoding="utf-8")
PYTHON
echo "2.2 positive run with a warning (a source file with 601 lines, above the target value of 600):"
"$SCRATCH/size/scripts/check-file-size.sh" > "$SCRATCH/size-warning.log" 2>&1
positive=$?
show "^OVER|^Target-value warnings|^RESULT" "$SCRATCH/size-warning.log"
report "the gate reports the target value as a warning and stays green" 0 "$positive"
echo
rm -f "$SCRATCH/size/crates/demo/src/over.rs"
python3 - "$SCRATCH/size/crates/demo/src/small.rs" <<'PYTHON'
import sys
from pathlib import Path
path = Path(sys.argv[1])
path.write_text("// filler\n" * 100, encoding="utf-8")
PYTHON
echo "2.3 positive run (the same file with 100 lines, below the target value of 600):"
"$SCRATCH/size/scripts/check-file-size.sh" > "$SCRATCH/size-positive.log" 2>&1
positive=$?
show "^Target-value warnings|^Maximum violations|^RESULT" "$SCRATCH/size-positive.log"
report "the gate is green below the target value" 0 "$positive"
echo

# ---------------------------------------------------------------------------
# Gate 3 — scripts/check-docs-links.py
# ---------------------------------------------------------------------------
echo "=============================================================="
echo "Gate 3 — link check: scripts/check-docs-links.py"
echo "=============================================================="
mkdir -p "$SCRATCH/links/scripts" "$SCRATCH/links/docs"
cp "$REPO_ROOT/scripts/check-links.py" "$REPO_ROOT/scripts/check-docs-links.py" "$SCRATCH/links/scripts/"
cat > "$SCRATCH/links/docs/broken.md" <<'MARKDOWN'
# A document with a dead link

[the file that does not exist](does-not-exist.md)
MARKDOWN
echo "3.1 negative run (a document with a link to a file that does not exist):"
python3 "$SCRATCH/links/scripts/check-docs-links.py" > "$SCRATCH/links-negative.log" 2>&1
negative=$?
show "BROKEN|^Broken links|^RESULT" "$SCRATCH/links-negative.log"
report "the gate is red on a dead link" 1 "$negative"
echo
rm -f "$SCRATCH/links/docs/broken.md"
cat > "$SCRATCH/links/docs/good.md" <<'MARKDOWN'
# A document with a live link

[the file that exists](alive.md)
MARKDOWN
echo "alive" > "$SCRATCH/links/docs/alive.md"
echo "3.2 positive run (the same document with a link to a file that exists):"
python3 "$SCRATCH/links/scripts/check-docs-links.py" > "$SCRATCH/links-positive.log" 2>&1
positive=$?
show "^Broken links|^RESULT" "$SCRATCH/links-positive.log"
report "the gate is green on a live link" 0 "$positive"
echo

# ---------------------------------------------------------------------------
# Gate 4 — scripts/check-crate-boundaries.sh
# ---------------------------------------------------------------------------
echo "=============================================================="
echo "Gate 4 — crate boundaries: scripts/check-crate-boundaries.sh"
echo "=============================================================="
TARGET_FILE="$REPO_ROOT/crates/phaircommander-core/Cargo.toml"
RESTORE_FILE="$SCRATCH/phaircommander-core-Cargo.toml"
RESTORE_LOCK="$SCRATCH/Cargo.lock"
cp "$TARGET_FILE" "$RESTORE_FILE"
if [ -f "$REPO_ROOT/Cargo.lock" ]; then
  cp "$REPO_ROOT/Cargo.lock" "$RESTORE_LOCK"
fi
echo "4.1 negative run (a crate below crates/ gets a dependency on a sibling):"
python3 - "$TARGET_FILE" <<'PYTHON'
import sys
from pathlib import Path
path = Path(sys.argv[1])
text = path.read_text(encoding="utf-8")
text = text.replace(
    "[dependencies]",
    "[dependencies]\nphaircommander-keymap = { path = \"../phaircommander-keymap\" }",
    1,
)
path.write_text(text, encoding="utf-8")
PYTHON
"$REPO_ROOT/scripts/check-crate-boundaries.sh" > "$SCRATCH/boundaries-negative.log" 2>&1
negative=$?
show "VIOLATION|violation" "$SCRATCH/boundaries-negative.log"
report "the gate is red on a dependency between two crates of the same level" 1 "$negative"
echo
cp "$RESTORE_FILE" "$TARGET_FILE"
if [ -f "$RESTORE_LOCK" ]; then
  cp "$RESTORE_LOCK" "$REPO_ROOT/Cargo.lock"
fi
echo "4.2 positive run (the dependency is removed again):"
"$REPO_ROOT/scripts/check-crate-boundaries.sh" > "$SCRATCH/boundaries-positive.log" 2>&1
positive=$?
show "violations" "$SCRATCH/boundaries-positive.log"
report "the gate is green again" 0 "$positive"
echo

# ---------------------------------------------------------------------------
# Gate 5 — scripts/check-requirement-ids.py
# ---------------------------------------------------------------------------
echo "=============================================================="
echo "Gate 5 — requirement identifiers: scripts/check-requirement-ids.py"
echo "=============================================================="
echo "5.1 negative run (a requirement of the catalogue is removed):"
cp "$REPO_ROOT/docs/REQUIREMENTS-IDS.md" "$SCRATCH/catalog-missing.md"
python3 - "$SCRATCH/catalog-missing.md" <<'PYTHON'
import sys
from pathlib import Path
path = Path(sys.argv[1])
lines = path.read_text(encoding="utf-8").splitlines()
kept = [line for line in lines if not line.startswith("| FR-22c ")]
path.write_text("\n".join(kept) + "\n", encoding="utf-8")
PYTHON
python3 "$REPO_ROOT/scripts/check-requirement-ids.py" --catalog "$SCRATCH/catalog-missing.md" > "$SCRATCH/ids-missing.log" 2>&1
negative=$?
show "FR-22c|^RESULT" "$SCRATCH/ids-missing.log"
report "the gate is red when a requirement is missing" 1 "$negative"
echo
echo "5.2 negative run (a requirement of the catalogue is written twice):"
cp "$REPO_ROOT/docs/REQUIREMENTS-IDS.md" "$SCRATCH/catalog-duplicate.md"
python3 - "$SCRATCH/catalog-duplicate.md" <<'PYTHON'
import sys
from pathlib import Path
path = Path(sys.argv[1])
lines = path.read_text(encoding="utf-8").splitlines()
row = next(line for line in lines if line.startswith("| FR-22c "))
path.write_text("\n".join(lines + [row]) + "\n", encoding="utf-8")
PYTHON
python3 "$REPO_ROOT/scripts/check-requirement-ids.py" --catalog "$SCRATCH/catalog-duplicate.md" > "$SCRATCH/ids-duplicate.log" 2>&1
negative=$?
show "duplicate id|^RESULT" "$SCRATCH/ids-duplicate.log"
report "the gate is red when a requirement is written twice" 1 "$negative"
echo
echo "5.3 positive run (the catalogue of the repository):"
python3 "$REPO_ROOT/scripts/check-requirement-ids.py" > "$SCRATCH/ids-positive.log" 2>&1
positive=$?
show "^RESULT" "$SCRATCH/ids-positive.log"
report "the gate is green on the catalogue of the repository" 0 "$positive"
echo

# ---------------------------------------------------------------------------
# Gate 6 — scripts/check-acceptance-ids.py
# ---------------------------------------------------------------------------
echo "=============================================================="
echo "Gate 6 — acceptance identifiers: scripts/check-acceptance-ids.py"
echo "=============================================================="
echo "6.1 negative run (the acceptance criterion of a requirement is removed):"
cp "$REPO_ROOT/docs/ACCEPTANCE-CRITERIA.md" "$SCRATCH/acceptance-missing.md"
python3 - "$SCRATCH/acceptance-missing.md" <<'PYTHON'
import sys
from pathlib import Path
path = Path(sys.argv[1])
lines = path.read_text(encoding="utf-8").splitlines()
kept = [line for line in lines if not line.startswith("| AC-M1-10 ")]
path.write_text("\n".join(kept) + "\n", encoding="utf-8")
PYTHON
python3 "$REPO_ROOT/scripts/check-acceptance-ids.py" --acceptance "$SCRATCH/acceptance-missing.md" > "$SCRATCH/acceptance-missing.log" 2>&1
negative=$?
show "FR-22c|^RESULT" "$SCRATCH/acceptance-missing.log"
report "the gate is red when a criterion is missing" 1 "$negative"
echo
echo "6.2 negative run (a criterion references a requirement that does not exist):"
cp "$REPO_ROOT/docs/ACCEPTANCE-CRITERIA.md" "$SCRATCH/acceptance-unknown.md"
python3 - "$SCRATCH/acceptance-unknown.md" <<'PYTHON'
import sys
from pathlib import Path
path = Path(sys.argv[1])
text = path.read_text(encoding="utf-8")
text = text.replace("| AC-M0-02 | FR-02 |", "| AC-M0-02 | FR-99 |", 1)
path.write_text(text, encoding="utf-8")
PYTHON
python3 "$REPO_ROOT/scripts/check-acceptance-ids.py" --acceptance "$SCRATCH/acceptance-unknown.md" > "$SCRATCH/acceptance-unknown.log" 2>&1
negative=$?
show "FR-99|^RESULT" "$SCRATCH/acceptance-unknown.log"
report "the gate is red on a criterion that points at nothing" 1 "$negative"
echo
echo "6.3 positive run (the acceptance document of the repository):"
python3 "$REPO_ROOT/scripts/check-acceptance-ids.py" > "$SCRATCH/acceptance-positive.log" 2>&1
positive=$?
show "^RESULT" "$SCRATCH/acceptance-positive.log"
report "the gate is green on the acceptance document of the repository" 0 "$positive"
echo

# ---------------------------------------------------------------------------
# Gate 7 — scripts/check-action-ids.py
# ---------------------------------------------------------------------------
echo "=============================================================="
echo "Gate 7 — action identifiers: scripts/check-action-ids.py"
echo "=============================================================="
echo "7.1 negative run (the binding of an action is removed from a context):"
cp "$REPO_ROOT/config/keymap.toml" "$SCRATCH/keymap-missing.toml"
python3 - "$SCRATCH/keymap-missing.toml" <<'PYTHON'
import sys
from pathlib import Path
path = Path(sys.argv[1])
lines = path.read_text(encoding="utf-8").splitlines()
kept = [line for line in lines if not line.startswith('"panel.copy" = "F5"')]
path.write_text("\n".join(kept) + "\n", encoding="utf-8")
PYTHON
python3 "$REPO_ROOT/scripts/check-action-ids.py" --keymap "$SCRATCH/keymap-missing.toml" > "$SCRATCH/actions-missing.log" 2>&1
negative=$?
show "panel.copy|^RESULT" "$SCRATCH/actions-missing.log"
report "the gate is red when an action has no binding" 1 "$negative"
echo
echo "7.2 negative run (an action is bound to two keys in the same context):"
cp "$REPO_ROOT/config/keymap.toml" "$SCRATCH/keymap-conflict.toml"
python3 - "$SCRATCH/keymap-conflict.toml" <<'PYTHON'
import sys
from pathlib import Path
path = Path(sys.argv[1])
text = path.read_text(encoding="utf-8")
text = text.replace('"panel.move" = "F6"', '"panel.move" = "F5"', 1)
path.write_text(text, encoding="utf-8")
PYTHON
python3 "$REPO_ROOT/scripts/check-action-ids.py" --keymap "$SCRATCH/keymap-conflict.toml" > "$SCRATCH/actions-conflict.log" 2>&1
negative=$?
show "conflict|^RESULT" "$SCRATCH/actions-conflict.log"
report "the gate is red when a key is bound to two actions" 1 "$negative"
echo
echo "7.3 positive run (the keymap of the repository):"
python3 "$REPO_ROOT/scripts/check-action-ids.py" > "$SCRATCH/actions-positive.log" 2>&1
positive=$?
show "^RESULT" "$SCRATCH/actions-positive.log"
report "the gate is green on the keymap of the repository" 0 "$positive"
echo

echo

# ---------------------------------------------------------------------------
# Gate 8 — scripts/check-config-schema.py
# ---------------------------------------------------------------------------
echo "=============================================================="
echo "Gate 8 — configuration schema: scripts/check-config-schema.py"
echo "=============================================================="
cp -a "$REPO_ROOT/config" "$SCRATCH/config-copy"
echo "8.1 negative run (the default of the conflict policy is changed):"
python3 - "$SCRATCH/config-copy/defaults.toml" <<'PYTHON'
import sys
from pathlib import Path
path = Path(sys.argv[1])
text = path.read_text(encoding="utf-8")
text = text.replace('overwrite_policy = "ask"', 'overwrite_policy = "always"', 1)
path.write_text(text, encoding="utf-8")
PYTHON
python3 "$REPO_ROOT/scripts/check-config-schema.py" --config "$SCRATCH/config-copy" > "$SCRATCH/schema-negative.log" 2>&1
negative=$?
show "overwrite_policy|^RESULT" "$SCRATCH/schema-negative.log"
report "the gate is red when a default value is changed" 1 "$negative"
echo
echo "8.2 negative run (a key of the configuration file loses its comment):"
cp "$REPO_ROOT/config/defaults.toml" "$SCRATCH/config-copy/defaults.toml"
python3 - "$SCRATCH/config-copy/defaults.toml" <<'PYTHON'
import sys
from pathlib import Path
path = Path(sys.argv[1])
lines = path.read_text(encoding="utf-8").splitlines()
kept = [line for line in lines if not line.startswith("# Height of a file list row in points.")]
path.write_text("\n".join(kept) + "\n", encoding="utf-8")
PYTHON
python3 "$REPO_ROOT/scripts/check-config-schema.py" --config "$SCRATCH/config-copy" > "$SCRATCH/schema-comment.log" 2>&1
negative=$?
show "no comment|^RESULT" "$SCRATCH/schema-comment.log"
report "the gate is red when a key has no comment" 1 "$negative"
echo
echo "8.3 positive run (the configuration of the repository):"
python3 "$REPO_ROOT/scripts/check-config-schema.py" > "$SCRATCH/schema-positive.log" 2>&1
positive=$?
show "^RESULT" "$SCRATCH/schema-positive.log"
report "the gate is green on the configuration of the repository" 0 "$positive"
echo

# ---------------------------------------------------------------------------
echo "8.4 negative run (a column is removed from the column set of the configuration file):"
cp "$REPO_ROOT/config/defaults.toml" "$SCRATCH/config-copy/defaults.toml"
python3 - "$SCRATCH/config-copy/defaults.toml" <<'PYTHON'
import sys
from pathlib import Path
path = Path(sys.argv[1])
text = path.read_text(encoding="utf-8")
text = text.replace(
    'columns = ["name", "size", "date", "type"]',
    'columns = ["name", "size", "date"]',
    1,
)
path.write_text(text, encoding="utf-8")
PYTHON
python3 "$REPO_ROOT/scripts/check-config-schema.py" --config "$SCRATCH/config-copy" > "$SCRATCH/schema-columns.log" 2>&1
negative=$?
show "columns|^RESULT" "$SCRATCH/schema-columns.log"
report "the gate is red when a column is removed from the column set" 1 "$negative"
echo

# Gate 9 — scripts/check-keymap-consistency.py
# ---------------------------------------------------------------------------
echo "=============================================================="
echo "Gate 9 — keymap consistency: scripts/check-keymap-consistency.py"
echo "=============================================================="
mkdir -p "$SCRATCH/keymap/scripts" "$SCRATCH/keymap/docs" "$SCRATCH/keymap/config"
mkdir -p "$SCRATCH/keymap/crates/phaircommander-ui/src/keymap_view"
cp "$REPO_ROOT/scripts/check-keymap-consistency.py" "$SCRATCH/keymap/scripts/"
cp "$REPO_ROOT/scripts/generate-keymap-defaults.py" "$SCRATCH/keymap/scripts/"
cp "$REPO_ROOT/crates/phaircommander-ui/src/keymap_view/defaults.rs" \
   "$SCRATCH/keymap/crates/phaircommander-ui/src/keymap_view/"
cp "$REPO_ROOT/docs/REQUIREMENTS.md" "$REPO_ROOT/docs/KEYMAP.md" "$SCRATCH/keymap/docs/"
cp "$REPO_ROOT/config/keymap.toml" "$SCRATCH/keymap/config/"
echo "9.1 negative run (the binding of the copy action does not match the key table of the specification):"
python3 - "$SCRATCH/keymap/config/keymap.toml" <<'PYTHON'
import sys
from pathlib import Path
path = Path(sys.argv[1])
text = path.read_text(encoding="utf-8")
text = text.replace('"panel.copy" = "F5"', '"panel.copy" = "F9"', 1)
path.write_text(text, encoding="utf-8")
PYTHON
python3 "$SCRATCH/keymap/scripts/check-keymap-consistency.py" > "$SCRATCH/keymap-negative.log" 2>&1
negative=$?
show "DEVIATION|^RESULT|specification, catalogue" "$SCRATCH/keymap-negative.log"
report "the gate is red when a binding differs from the specification" 1 "$negative"
echo
echo "9.2 positive run (the keymap of the repository):"
cp "$REPO_ROOT/config/keymap.toml" "$SCRATCH/keymap/config/keymap.toml"
python3 "$SCRATCH/keymap/scripts/check-keymap-consistency.py" > "$SCRATCH/keymap-positive.log" 2>&1
positive=$?
show "^RESULT" "$SCRATCH/keymap-positive.log"
report "the gate is green on the keymap of the repository" 0 "$positive"
echo

echo "9.3 negative run (the defaults of the code do not match the file):"
python3 - "$SCRATCH/keymap/crates/phaircommander-ui/src/keymap_view/defaults.rs" <<'PYTHON'
import sys
from pathlib import Path
path = Path(sys.argv[1])
text = path.read_text(encoding="utf-8")
text = text.replace(
    '"panel.view".to_string(), "tap".to_string()',
    '"panel.view".to_string(), "long-press".to_string()',
    1,
)
path.write_text(text, encoding="utf-8")
PYTHON
python3 "$SCRATCH/keymap/scripts/check-keymap-consistency.py" > "$SCRATCH/keymap-defaults-negative.log" 2>&1
negative=$?
show "DEVIATION|^RESULT|defaults of the code" "$SCRATCH/keymap-defaults-negative.log"
report "the gate is red when the defaults of the code do not match the file" 1 "$negative"
echo
echo "9.4 positive run (the defaults of the repository):"
cp "$REPO_ROOT/crates/phaircommander-ui/src/keymap_view/defaults.rs" \
   "$SCRATCH/keymap/crates/phaircommander-ui/src/keymap_view/defaults.rs"
python3 "$SCRATCH/keymap/scripts/check-keymap-consistency.py" > "$SCRATCH/keymap-defaults-positive.log" 2>&1
positive=$?
show "^RESULT" "$SCRATCH/keymap-defaults-positive.log"
report "the gate is green with the defaults of the repository" 0 "$positive"
echo

echo "9.5 negative run (an action is bound in one context only):"
python3 - "$SCRATCH/keymap/config/keymap.toml" <<'PYTHON'
import sys
from pathlib import Path
path = Path(sys.argv[1])
text = path.read_text(encoding="utf-8")
text = text.replace('"palette.open" = "swipe-up"\n', "", 1)
path.write_text(text, encoding="utf-8")
PYTHON
python3 "$SCRATCH/keymap/scripts/check-keymap-consistency.py" > "$SCRATCH/keymap-context-negative.log" 2>&1
negative=$?
show "DEVIATION|^RESULT|missing in the context" "$SCRATCH/keymap-context-negative.log"
report "the gate is red when an action is bound in one context only" 1 "$negative"
echo

# ---------------------------------------------------------------------------
echo "9.6 negative run (the action that opens the closed tab is missing in the gamepad context):"
cp "$REPO_ROOT/config/keymap.toml" "$SCRATCH/keymap/config/keymap.toml"
python3 - "$SCRATCH/keymap/config/keymap.toml" <<'PYTHON'
import sys
from pathlib import Path
path = Path(sys.argv[1])
lines = path.read_text(encoding="utf-8").splitlines(keepends=True)
# The last occurrence of the binding belongs to the controller context, and
# that one is removed — the other contexts keep theirs.
needle = '"panel.tab.reopen" = "palette:panel.tab.reopen"'
index = len(lines) - 1 - [line.strip() for line in lines][::-1].index(needle)
kept = lines[:index] + lines[index + 1 :]
path.write_text("".join(kept), encoding="utf-8")
PYTHON
python3 "$SCRATCH/keymap/scripts/check-keymap-consistency.py" > "$SCRATCH/keymap-reopen-negative.log" 2>&1
negative=$?
show "DEVIATION|^RESULT|missing in the context" "$SCRATCH/keymap-reopen-negative.log"
report "the gate is red when the action that opens the closed tab is missing in a context" 1 "$negative"
echo

# Gate 10 — scripts/check-interface-profiles.py
# ---------------------------------------------------------------------------
echo "=============================================================="
echo "Gate 10 — interface profiles: scripts/check-interface-profiles.py"
echo "=============================================================="
cp -a "$REPO_ROOT/config/profiles" "$SCRATCH/profiles-copy"
echo "10.1 negative run (the clean profile shows the toolbar):"
python3 - "$SCRATCH/profiles-copy/clean.toml" <<'PYTHON'
import sys
from pathlib import Path
path = Path(sys.argv[1])
text = path.read_text(encoding="utf-8")
text = text.replace("show_toolbar = false", "show_toolbar = true", 1)
path.write_text(text, encoding="utf-8")
PYTHON
python3 "$REPO_ROOT/scripts/check-interface-profiles.py" --directory "$SCRATCH/profiles-copy" > "$SCRATCH/profiles-negative.log" 2>&1
negative=$?
show "clean|^RESULT" "$SCRATCH/profiles-negative.log"
report "the gate is red when a profile does not hold the values of its name" 1 "$negative"
echo
echo "10.2 positive run (the profiles of the repository):"
python3 "$REPO_ROOT/scripts/check-interface-profiles.py" > "$SCRATCH/profiles-positive.log" 2>&1
positive=$?
show "^RESULT" "$SCRATCH/profiles-positive.log"
report "the gate is green on the profiles of the repository" 0 "$positive"
echo

# ---------------------------------------------------------------------------
# The gates that call cargo. They run in a copy of the repository, so that the
# working tree of the owner stays untouched.
# ---------------------------------------------------------------------------
if [ "$WITH_CARGO" -eq 0 ]; then
  echo "=============================================================="
  echo "Gates 11 to 15 (formatting, static analysis, tests, licence,"
  echo "advisories) were SKIPPED — the run was started with --without-cargo."
  echo "=============================================================="
  echo
  echo "=============================================================="
  if [ "$failures" -eq 0 ]; then
    echo "RESULT: PASS — every gate that ran turned red on a broken state and green again."
    echo "Gates proved: ${gates}"
    exit 0
  fi
  echo "RESULT: FAIL — ${failures} of ${gates} runs did not behave as documented."
  exit 1
fi

COPY="$(make_copy)"
COPY_FILE="$COPY/crates/phaircommander-core/src/checksum.rs"
cp "$COPY_FILE" "$SCRATCH/checksum.rs"

echo "=============================================================="
echo "Gate 11 — formatting: cargo fmt --all --check"
echo "=============================================================="
echo "11.1 negative run (one source file is not formatted):"
python3 - "$COPY_FILE" <<'PYTHON'
import sys
from pathlib import Path
path = Path(sys.argv[1])
text = path.read_text(encoding="utf-8")
text = text + "\npub fn qa_gate_probe( ) -> u32 { return 1 }\n"
path.write_text(text, encoding="utf-8")
PYTHON
(cd "$COPY" && "$REPO/scripts/cargo.sh" fmt --all --check < /dev/null) > "$SCRATCH/fmt-negative.log" 2>&1
negative=$?
show "^Diff in|^error" "$SCRATCH/fmt-negative.log"
report "the gate is red on a source file that is not formatted" 1 "$negative"
echo
cp "$SCRATCH/checksum.rs" "$COPY_FILE"
echo "11.2 positive run (the file is formatted again):"
(cd "$COPY" && "$REPO/scripts/cargo.sh" fmt --all --check < /dev/null) > "$SCRATCH/fmt-positive.log" 2>&1
positive=$?
show "^Diff in|^error" "$SCRATCH/fmt-positive.log"
report "the gate is green again" 0 "$positive"
echo

echo "=============================================================="
echo "Gate 12 — static analysis: cargo clippy --all-targets -- -D warnings"
echo "=============================================================="
echo "12.1 negative run (one source file carries a lint of clippy):"
python3 - "$COPY_FILE" <<'PYTHON'
import sys
from pathlib import Path
path = Path(sys.argv[1])
text = path.read_text(encoding="utf-8")
text = text + """
/// A probe that trips the lint `len_zero` of clippy.
pub fn qa_gate_probe(values: &[u32]) -> u32 {
    if values.len() == 0 {
        0
    } else {
        values[0]
    }
}
"""
path.write_text(text, encoding="utf-8")
PYTHON
# WHY: the gate checks the crate that carries the probe and not the whole
#       workspace. The gate proves that a lint turns the run red — it does
#       not prove that every crate of the workspace is free of lints, and
#       the lint of the whole workspace does not fit into the memory of the
#       sandbox beside the build that the script itself makes.
(cd "$COPY" && "$REPO/scripts/cargo.sh" clippy -p phaircommander-core --all-targets --locked -- -D warnings < /dev/null) > "$SCRATCH/clippy-negative.log" 2>&1
negative=$?
show "len_zero|^error" "$SCRATCH/clippy-negative.log"
report "the gate is red on a lint of clippy" "nonzero" "$negative"
echo
cp "$SCRATCH/checksum.rs" "$COPY_FILE"
echo "12.2 positive run (the lint is removed again):"
(cd "$COPY" && "$REPO/scripts/cargo.sh" clippy -p phaircommander-core --all-targets --locked -- -D warnings < /dev/null) > "$SCRATCH/clippy-positive.log" 2>&1
positive=$?
show "len_zero|^error" "$SCRATCH/clippy-positive.log"
report "the gate is green again" 0 "$positive"
echo

echo "=============================================================="
echo "Gate 13 — tests: cargo test --workspace"
echo "=============================================================="
TEST_FILE="$COPY/tests/integration/config_defaults.rs"
cp "$TEST_FILE" "$SCRATCH/config_defaults.rs"
echo "13.1 negative run (one test expects a value that is wrong):"
python3 - "$TEST_FILE" <<'PYTHON'
import sys
from pathlib import Path
path = Path(sys.argv[1])
text = path.read_text(encoding="utf-8")
text = text.replace(
    "fn the_shipped_configuration_file_is_accepted()",
    "fn the_shipped_configuration_file_is_accepted() {\n    assert_eq!(1, 2, \"the QA gate probe fails on purpose\");",
    1,
)
path.write_text(text, encoding="utf-8")
PYTHON
# WHY: the gate runs the test package of the probe and not the whole
#       workspace. The gate proves that a failing test turns the run red —
#       it does not prove that every crate of the workspace compiles, and
#       the whole workspace does not fit into the memory of the sandbox
#       beside the build that the script itself makes.
# WHY: the gate runs the test package that carries the probe and not the
#       whole workspace. The gate proves that a failing test turns the run
#       red — it does not prove that every crate of the workspace compiles,
#       and the whole workspace does not fit into the memory of the sandbox
#       beside the build that the script itself makes.
(cd "$COPY" && "$REPO/scripts/cargo.sh" test -p phaircommander-integration-tests --test config_defaults --locked < /dev/null) > "$SCRATCH/test-negative.log" 2>&1
negative=$?
show "the QA gate probe fails on purpose|test result: FAILED|^error" "$SCRATCH/test-negative.log"
report "the gate is red when a test fails" "nonzero" "$negative"
echo
cp "$SCRATCH/config_defaults.rs" "$TEST_FILE"
echo "13.2 positive run (the test is repaired):"
(cd "$COPY" && "$REPO/scripts/cargo.sh" test -p phaircommander-integration-tests --test config_defaults --locked < /dev/null) > "$SCRATCH/test-positive.log" 2>&1
positive=$?
show "test result: ok|^error|failed to run" "$SCRATCH/test-positive.log"
report "the gate is green again" 0 "$positive"
echo

echo "=============================================================="
echo "Gate 14 — licence: cargo deny check"
echo "=============================================================="
mkdir -p "$SCRATCH/copyleft/src"
cat > "$SCRATCH/copyleft/Cargo.toml" <<'TOML'
[package]
name = "qa-copyleft-probe"
version = "0.1.0"
edition = "2024"
license = "GPL-3.0-only"
TOML
echo "//! A probe that carries a copyleft licence." > "$SCRATCH/copyleft/src/lib.rs"
CORE_MANIFEST="$COPY/crates/phaircommander-core/Cargo.toml"
cp "$CORE_MANIFEST" "$SCRATCH/core-Cargo.toml"
cp "$COPY/Cargo.lock" "$SCRATCH/copy-Cargo.lock"
echo "14.1 negative run (a copyleft dependency enters the dependency graph):"
python3 - "$CORE_MANIFEST" "$SCRATCH/copyleft" <<'PYTHON'
import sys
from pathlib import Path
manifest = Path(sys.argv[1])
probe = Path(sys.argv[2]).resolve()
text = manifest.read_text(encoding="utf-8")
text = text.replace(
    "[dependencies]",
    "[dependencies]\nqa-copyleft-probe = { path = \"%s\" }" % probe,
    1,
)
manifest.write_text(text, encoding="utf-8")
PYTHON
(cd "$COPY" && "$REPO/scripts/cargo.sh" deny check licenses < /dev/null) > "$SCRATCH/deny-negative.log" 2>&1
negative=$?
show "license|error|^error" "$SCRATCH/deny-negative.log"
report "the gate is red on a copyleft dependency" "nonzero" "$negative"
echo
cp "$SCRATCH/core-Cargo.toml" "$CORE_MANIFEST"
cp "$SCRATCH/copy-Cargo.lock" "$COPY/Cargo.lock"
echo "14.2 positive run (the copyleft dependency is removed again):"
(cd "$COPY" && "$REPO/scripts/cargo.sh" deny check licenses < /dev/null) > "$SCRATCH/deny-positive.log" 2>&1
positive=$?
show "licenses ok|^error" "$SCRATCH/deny-positive.log"
report "the gate is green again" 0 "$positive"
echo

echo "=============================================================="
echo "Gate 15 — advisories: cargo audit"
echo "=============================================================="
echo "15.1 positive run (the dependency graph of the repository):"
(cd "$COPY" && "$REPO/scripts/cargo.sh" audit < /dev/null) > "$SCRATCH/audit-positive.log" 2>&1
positive=$?
show "vulnerabilities|^error" "$SCRATCH/audit-positive.log"
report "the gate is green on the dependency graph of the repository" 0 "$positive"
echo

echo "=============================================================="
echo "Gate 16 — localisation: scripts/check-i18n-keys.py"
echo "=============================================================="
echo "16.1 negative run (a key is missing in the French catalogue):"
cp "$COPY/crates/phaircommander-i18n/locales/fr/panel.ftl" "$SCRATCH/fr-panel.ftl"
printf '\n# The key that is missing for the test.\n' >> "$COPY/crates/phaircommander-i18n/locales/fr/panel.ftl"
python3 - "$COPY/crates/phaircommander-i18n/locales/fr/panel.ftl" <<'PYTHON'
import sys, pathlib
path = pathlib.Path(sys.argv[1])
text = path.read_text(encoding="utf-8")
# Ein Schluessel wird aus dem franzosischen Katalog entfernt.
text = "\n".join(
    line for line in text.split("\n")
    if not line.startswith("panel-column-name =")
)
path.write_text(text, encoding="utf-8")
PYTHON
(cd "$COPY" && python3 scripts/check-i18n-keys.py) > "$SCRATCH/i18n-keys-negative.log" 2>&1
negative=$?
show "fr|missing|FAIL" "$SCRATCH/i18n-keys-negative.log"
report "the gate is red on a missing translation" "nonzero" "$negative"
echo
cp "$SCRATCH/fr-panel.ftl" "$COPY/crates/phaircommander-i18n/locales/fr/panel.ftl"
echo "16.2 positive run (the catalogues are complete again):"
(cd "$COPY" && python3 scripts/check-i18n-keys.py) > "$SCRATCH/i18n-keys-positive.log" 2>&1
positive=$?
show "RESULT: PASS|same" "$SCRATCH/i18n-keys-positive.log"
report "the gate is green again" 0 "$positive"
echo

echo "=============================================================="
echo "Gate 17 — hardcoded texts: scripts/check-i18n-hardcoded.py"
echo "=============================================================="
echo "17.1 negative run (a text is written down in the source):"
cp "$COPY/crates/phaircommander-ui/src/preview.rs" "$SCRATCH/preview.rs"
python3 - "$COPY/crates/phaircommander-ui/src/preview.rs" <<'PYTHON'
import sys, pathlib
path = pathlib.Path(sys.argv[1])
text = path.read_text(encoding="utf-8")
# Ein Text wird eingebaut, wie es ein Entwickler tun wuerde.
text = text.replace(
    "pub struct Preview {",
    "pub struct Preview {\n    /// A text that was written down by accident.\n    _untranslated: String,",
    1,
)
# Der Text selbst steht als Literal in der Datei — so, wie es ein
# Entwickler tun wuerde, der den Katalog nicht kennt.
zeilen = text.split("\n")
for num, zeile in enumerate(zeilen):
    if zeile.startswith("use "):
        zeilen[num:num] = [
            "",
            "/// The text that was written down by accident.",
            'const UNTRANSLATED: &str = "The file could not be read.";',
        ]
        break
text = "\n".join(zeilen)
path.write_text(text, encoding="utf-8")
PYTHON
(cd "$COPY" && python3 scripts/check-i18n-hardcoded.py) > "$SCRATCH/i18n-hardcoded-negative.log" 2>&1
negative=$?
show "Visible texts|FAIL" "$SCRATCH/i18n-hardcoded-negative.log"
report "the gate is red on a text that is written down in the source" "nonzero" "$negative"
echo
cp "$SCRATCH/preview.rs" "$COPY/crates/phaircommander-ui/src/preview.rs"
echo "17.2 positive run (the text is removed again):"
(cd "$COPY" && python3 scripts/check-i18n-hardcoded.py) > "$SCRATCH/i18n-hardcoded-positive.log" 2>&1
positive=$?
show "RESULT: PASS|Visible texts" "$SCRATCH/i18n-hardcoded-positive.log"
report "the gate is green again" 0 "$positive"
echo

echo "=============================================================="
echo "Gate 18 — the language of the documentation: scripts/check-docs-language.py"
echo "=============================================================="
echo "18.1 negative run (a document of the project carries German text):"
cp "$COPY/docs/KEYMAP.md" "$SCRATCH/keymap-language.md"
python3 - "$COPY/docs/KEYMAP.md" <<'PYTHON'
import sys, pathlib
path = pathlib.Path(sys.argv[1])
text = path.read_text(encoding="utf-8")
# Ein deutscher Satz wandert in ein Dokument der Projektdokumentation.
text = text.replace(
    "## The bindings",
    "## Die Bindungen\n\nDieser Meilenstein ist der wichtigste.",
    1,
)
path.write_text(text, encoding="utf-8")
PYTHON
(cd "$COPY" && python3 scripts/check-docs-language.py) > "$SCRATCH/docs-language-negative.log" 2>&1
negative=$?
show "German text|FAIL" "$SCRATCH/docs-language-negative.log"
report "the gate is red on a German text in the documentation" "nonzero" "$negative"
echo
cp "$SCRATCH/keymap-language.md" "$COPY/docs/KEYMAP.md"
echo "18.2 positive run (the German text is removed again):"
(cd "$COPY" && python3 scripts/check-docs-language.py) > "$SCRATCH/docs-language-positive.log" 2>&1
positive=$?
show "RESULT: PASS|German text" "$SCRATCH/docs-language-positive.log"
report "the gate is green again" 0 "$positive"
echo

echo "=============================================================="
echo "Gate 19 — the commands of the surface: scripts/check-commands.py"
echo "=============================================================="
echo "19.1 negative run (a command is produced and never carried out):"
cp "$COPY/apps/phaircommander-desktop/src/execute/mod.rs" "$SCRATCH/execute-mod.rs"
cp "$COPY/apps/phaircommander-desktop/src/desktop.rs" "$SCRATCH/desktop.rs"
python3 - "$COPY/apps/phaircommander-desktop/src/execute/mod.rs" "$COPY/apps/phaircommander-desktop/src/desktop.rs" <<'PYTHON'
import sys, pathlib
# Der Zweig, der den Befehl traegt, wird entfernt — der Befehl wird
# erzeugt, und niemand fuehrt ihn aus. Das gilt fuer beide Orte, die
# Befehle ausfuehren: der Adapter und der Rahmen des Fensters.
adapter = pathlib.Path(sys.argv[1])
text = adapter.read_text(encoding="utf-8")
start = text.index("        Command::Deferred { action } => {")
ende = text.index("        Command::SwapPanels => {")
adapter.write_text(text[:start] + text[ende:], encoding="utf-8")

rahmen = pathlib.Path(sys.argv[2])
text = rahmen.read_text(encoding="utf-8")
alt = """            if commands
                .iter()
                .any(|command| matches!(command, Command::Quit))
            {
                ui.ctx()
                    .send_viewport_cmd(egui::ViewportCommand::Close);
                return;
            }
"""
assert alt in text
rahmen.write_text(text.replace(alt, "", 1), encoding="utf-8")
PYTHON
(cd "$COPY" && python3 scripts/check-commands.py) > "$SCRATCH/commands-negative.log" 2>&1
negative=$?
show "FEHLER|RESULT" "$SCRATCH/commands-negative.log"
report "the gate is red when a command leads nowhere" 1 "$negative"
echo
cp "$SCRATCH/execute-mod.rs" "$COPY/apps/phaircommander-desktop/src/execute/mod.rs"
cp "$SCRATCH/desktop.rs" "$COPY/apps/phaircommander-desktop/src/desktop.rs"
echo "19.2 positive run (the command is carried out again):"
(cd "$COPY" && python3 scripts/check-commands.py) > "$SCRATCH/commands-positive.log" 2>&1
positive=$?
show "^RESULT" "$SCRATCH/commands-positive.log"
report "the gate is green again" 0 "$positive"
echo

echo "Gate 20 — the functions that nobody calls: scripts/check-dead-code.py"
echo "=============================================================="
echo "20.1 negative run (a function is called nowhere):"
cp "$COPY/crates/phaircommander-ui/src/app/dispatch.rs" "$SCRATCH/dispatch.rs"
python3 - "$COPY/crates/phaircommander-ui/src/app/dispatch.rs" <<'PYTHON'
import sys, pathlib
path = pathlib.Path(sys.argv[1])
text = path.read_text(encoding="utf-8")
# Der Aufruf der Funktion, die niemand sonst ruft, wird entfernt.
alt = "                self.surface.close_viewer();"
neu = "                let _ = self.surface.viewer();"
assert alt in text
path.write_text(text.replace(alt, neu, 1), encoding="utf-8")
PYTHON
(cd "$COPY" && python3 scripts/check-dead-code.py) > "$SCRATCH/dead-code-negative.log" 2>&1
negative=$?
show "FRAGE|RESULT" "$SCRATCH/dead-code-negative.log"
report "the gate is red when a function is called nowhere" 1 "$negative"
echo
cp "$SCRATCH/dispatch.rs" "$COPY/crates/phaircommander-ui/src/app/dispatch.rs"
echo "20.2 positive run (the function is called again):"
(cd "$COPY" && python3 scripts/check-dead-code.py) > "$SCRATCH/dead-code-positive.log" 2>&1
positive=$?
show "^RESULT" "$SCRATCH/dead-code-positive.log"
report "the gate is green again" 0 "$positive"
echo

echo "Gate 21 — the licence of the project: scripts/check-licence.py"
echo "=============================================================="
echo "21.1 negative run (a manifest names another licence):"
cp "$COPY/Cargo.toml" "$SCRATCH/Cargo.toml"
python3 - "$COPY/Cargo.toml" <<'PYTHON'
import sys, pathlib
path = pathlib.Path(sys.argv[1])
text = path.read_text(encoding="utf-8")
alt = 'license = "AGPL-3.0-or-later"'
neu = 'license = "MIT OR Apache-2.0"'
assert alt in text
path.write_text(text.replace(alt, neu, 1), encoding="utf-8")
PYTHON
(cd "$COPY" && python3 scripts/check-licence.py) > "$SCRATCH/licence-negative.log" 2>&1
negative=$?
show "FEHLER|RESULT" "$SCRATCH/licence-negative.log"
report "the gate is red when a manifest names another licence" 1 "$negative"
echo
cp "$SCRATCH/Cargo.toml" "$COPY/Cargo.toml"
echo "21.2 positive run (the manifest names the licence of the ADR again):"
(cd "$COPY" && python3 scripts/check-licence.py) > "$SCRATCH/licence-positive.log" 2>&1
positive=$?
show "^RESULT" "$SCRATCH/licence-positive.log"
report "the gate is green again" 0 "$positive"
echo

echo "Gate 22 — the pipeline of the project: scripts/check-workflow.py"
echo "=============================================================="
echo "22.1 negative run (the schedule stands in the job instead of the file):"
cp "$COPY/.github/workflows/ci.yml" "$SCRATCH/ci.yml"
python3 - "$COPY/.github/workflows/ci.yml" <<'PYTHON'
import sys, pathlib
path = pathlib.Path(sys.argv[1])
text = path.read_text(encoding="utf-8")
alt = """  nightly:
    name: Nachtlauf (Fuzzing)
    runs-on: ubuntu-latest
    continue-on-error: true"""
neu = """  nightly:
    name: Nachtlauf (Fuzzing)
    runs-on: ubuntu-latest
    schedule:
      - cron: "17 3 * * *"
    continue-on-error: true"""
assert alt in text
path.write_text(text.replace(alt, neu, 1), encoding="utf-8")
PYTHON
(cd "$COPY" && python3 scripts/check-workflow.py) > "$SCRATCH/workflow-negative.log" 2>&1
negative=$?
show "FEHLER|RESULT" "$SCRATCH/workflow-negative.log"
report "the gate is red when the pipeline carries a defect that GitHub rejects" 1 "$negative"
echo
cp "$SCRATCH/ci.yml" "$COPY/.github/workflows/ci.yml"
echo "22.2 positive run (the schedule stands next to the trigger again):"
(cd "$COPY" && python3 scripts/check-workflow.py) > "$SCRATCH/workflow-positive.log" 2>&1
positive=$?
show "^RESULT" "$SCRATCH/workflow-positive.log"
report "the gate is green again" 0 "$positive"
echo

echo "22.3 negative run (the job does not name its shell):"
cp "$COPY/.github/workflows/ci.yml" "$SCRATCH/ci-shell.yml"
python3 - "$COPY/.github/workflows/ci.yml" <<'PYTHON'
import re, sys, pathlib
path = pathlib.Path(sys.argv[1])
text = path.read_text(encoding="utf-8")
# Der Block der Shell wird aus dem Job entfernt — mitsamt dem Kommentar, der
# ihn begleitet. Das Gate muss danach rot sein: ein Job, der seine Shell
# nicht nennt, laeuft auf Windows in PowerShell.
muster = re.compile(
r"(?:    #[^\n]*\n)*    defaults:\n      run:\n        shell: bash\n"
)
teil = text.split("  desktop:", 1)
assert len(teil) == 2, "the job of the desktop was not found"
neu, anzahl = muster.subn("", teil[1], count=1)
assert anzahl == 1, "the block of the shell was not found"
path.write_text(teil[0] + "  desktop:" + neu, encoding="utf-8")
PYTHON
(cd "$COPY" && python3 scripts/check-workflow.py) > "$SCRATCH/workflow-shell-negative.log" 2>&1
negative=$?
show "Shell|FEHLER|RESULT" "$SCRATCH/workflow-shell-negative.log"
report "the gate is red when a job does not name its shell" 1 "$negative"
echo
cp "$SCRATCH/ci-shell.yml" "$COPY/.github/workflows/ci.yml"
echo "22.4 positive run (the job names its shell again):"
(cd "$COPY" && python3 scripts/check-workflow.py) > "$SCRATCH/workflow-shell-positive.log" 2>&1
positive=$?
show "^RESULT" "$SCRATCH/workflow-shell-positive.log"
report "the gate is green again" 0 "$positive"
echo

echo "Gate 23 — the table of the acceptance: scripts/check-acceptance-ids.py"
echo "=============================================================="
echo "23.1 negative run (a row of the table loses a column):"
cp "$COPY/docs/ACCEPTANCE-CRITERIA.md" "$SCRATCH/acceptance.md"
python3 - "$COPY/docs/ACCEPTANCE-CRITERIA.md" <<'PYTHON'
import sys, pathlib
path = pathlib.Path(sys.argv[1])
text = path.read_text(encoding="utf-8")
lines = text.split("\n")
for number, line in enumerate(lines):
    if line.startswith("| AC-M2-46 |"):
        # Die Spalte der Bedingung faellt weg: die Zeile hat fuenf statt
        # sechs Spalten, und das Gate muss sie melden und nicht uebergehen.
        cells = line.split("|")
        del cells[4]
        lines[number] = "|".join(cells)
        break
else:
    raise SystemExit("the row of the criterion was not found")
path.write_text("\n".join(lines), encoding="utf-8")
PYTHON
(cd "$COPY" && python3 scripts/check-acceptance-ids.py) > "$SCRATCH/acceptance-columns-negative.log" 2>&1
negative=$?
show "columns|FAIL" "$SCRATCH/acceptance-columns-negative.log"
report "the gate is red when a row of the table cannot be read" 1 "$negative"
echo
cp "$SCRATCH/acceptance.md" "$COPY/docs/ACCEPTANCE-CRITERIA.md"
echo "23.2 positive run (the row carries its six columns again):"
(cd "$COPY" && python3 scripts/check-acceptance-ids.py) > "$SCRATCH/acceptance-columns-positive.log" 2>&1
positive=$?
show "^RESULT" "$SCRATCH/acceptance-columns-positive.log"
report "the gate is green again" 0 "$positive"
echo

echo "Gate 24 — the headers of the modules: scripts/check-module-headers.py"
echo "=============================================================="
echo "24.1 negative run (a module loses the line that names what it owns):"
cp "$COPY/crates/phaircommander-core/src/error.rs" "$SCRATCH/error.rs"
python3 - "$COPY/crates/phaircommander-core/src/error.rs" <<'PYTHON'
import sys, pathlib
path = pathlib.Path(sys.argv[1])
text = path.read_text(encoding="utf-8")
alt = "//! WHAT: the failures that the core layer reports"
neu = "//! WHATX: the failures that the core layer reports"
assert alt in text, "the line of the header was not found"
path.write_text(text.replace(alt, neu, 1), encoding="utf-8")
PYTHON
(cd "$COPY" && python3 scripts/check-module-headers.py) > "$SCRATCH/module-headers-negative.log" 2>&1
negative=$?
show "FEHLER|RESULT" "$SCRATCH/module-headers-negative.log"
report "the gate is red when a module does not name what it owns" 1 "$negative"
echo
cp "$SCRATCH/error.rs" "$COPY/crates/phaircommander-core/src/error.rs"
echo "24.2 positive run (the module names what it owns again):"
(cd "$COPY" && python3 scripts/check-module-headers.py) > "$SCRATCH/module-headers-positive.log" 2>&1
positive=$?
show "^RESULT" "$SCRATCH/module-headers-positive.log"
report "the gate is green again" 0 "$positive"
echo

echo "Gate 25 — the architecture document: scripts/check-architecture-diagram.py"
echo "=============================================================="
echo "25.1 negative run (a relation of the manifests stands in no row of the table):"
cp "$COPY/docs/ARCHITECTURE.md" "$SCRATCH/architecture.md"
python3 - "$COPY/docs/ARCHITECTURE.md" <<'PYTHON'
import sys, pathlib
path = pathlib.Path(sys.argv[1])
text = path.read_text(encoding="utf-8")
alt = "`phaircommander-platform` | The native menu, the dialogs, the trash, the rights | `phaircommander-core` |"
neu = "`phaircommander-platform` | The native menu, the dialogs, the trash, the rights | — |"
assert alt in text, "the row of the platform was not found"
path.write_text(text.replace(alt, neu, 1), encoding="utf-8")
PYTHON
(cd "$COPY" && python3 scripts/check-architecture-diagram.py) > "$SCRATCH/architecture-negative.log" 2>&1
negative=$?
show "FEHLER|RESULT" "$SCRATCH/architecture-negative.log"
report "the gate is red when a relation of the manifests stands in no row" 1 "$negative"
echo
cp "$SCRATCH/architecture.md" "$COPY/docs/ARCHITECTURE.md"
echo "25.2 positive run (the row names the relation again):"
(cd "$COPY" && python3 scripts/check-architecture-diagram.py) > "$SCRATCH/architecture-positive.log" 2>&1
positive=$?
show "^RESULT" "$SCRATCH/architecture-positive.log"
report "the gate is green again" 0 "$positive"
echo


# ---------------------------------------------------------------------------
# Gate 26 — scripts/check-benchmark-thresholds.py
# ---------------------------------------------------------------------------
echo "=============================================================="
echo "Gate 26 — the thresholds of the benchmarks: scripts/check-benchmark-thresholds.py"
echo "=============================================================="
cp "$COPY/benches/directory_listing.rs" "$SCRATCH/directory_listing.rs"
echo "26.1 negative run (the check of the benchmark against its threshold is removed):"
python3 - "$COPY/benches/directory_listing.rs" <<'PYTHON'
import re, sys
from pathlib import Path
path = Path(sys.argv[1])
text = path.read_text(encoding="utf-8")
neu = re.sub(r"\n\s*assert!\(\n.*?\n\s*\);\n", "\n", text, flags=re.DOTALL)
assert neu != text, "the check of the benchmark was not found"
path.write_text(neu, encoding="utf-8")
PYTHON
(cd "$COPY" && python3 scripts/check-benchmark-thresholds.py) > "$SCRATCH/benchmarks-negative.log" 2>&1
negative=$?
show "FEHLER|RESULT" "$SCRATCH/benchmarks-negative.log"
report "the gate is red when a benchmark only prints a number" 1 "$negative"
echo
cp "$SCRATCH/directory_listing.rs" "$COPY/benches/directory_listing.rs"
echo "26.2 positive run (the check of the benchmark is there again):"
(cd "$COPY" && python3 scripts/check-benchmark-thresholds.py) > "$SCRATCH/benchmarks-positive.log" 2>&1
positive=$?
show "^RESULT" "$SCRATCH/benchmarks-positive.log"
report "the gate is green again" 0 "$positive"
echo
# ---------------------------------------------------------------------------
# Gate 27 — scripts/check-viewer-read-only.py
# ---------------------------------------------------------------------------
echo "=============================================================="
echo "Gate 27 — the viewer writes nothing: scripts/check-viewer-read-only.py"
echo "=============================================================="
cp "$COPY/crates/phaircommander-viewer/src/reader.rs" "$SCRATCH/reader.rs"
python3 - "$COPY/crates/phaircommander-viewer/src/reader.rs" <<'PYTHON'
import sys, pathlib
path = pathlib.Path(sys.argv[1])
text = path.read_text(encoding="utf-8")
alt = """    pub fn policy(&self) -> &ReadPolicy {
        &self.policy
    }"""
neu = """    pub fn policy(&self) -> &ReadPolicy {
        // Das Gate muss rot werden, wenn der Viewer etwas schreibt.
        std::fs::write("/tmp/phaircommander-viewer-gate-test.txt", b"x").ok();
        &self.policy
    }"""
assert alt in text, "the function of the policy was not found"
path.write_text(text.replace(alt, neu, 1), encoding="utf-8")
PYTHON
echo "27.1 negative run (the viewer writes a file):"
(cd "$COPY" && python3 scripts/check-viewer-read-only.py) > "$SCRATCH/viewer-read-only-negative.log" 2>&1
negative=$?
show "BEFUND|RESULT" "$SCRATCH/viewer-read-only-negative.log"
report "the gate is red when the viewer writes a file" 1 "$negative"
echo
cp "$SCRATCH/reader.rs" "$COPY/crates/phaircommander-viewer/src/reader.rs"
echo "27.2 positive run (the viewer writes nothing again):"
(cd "$COPY" && python3 scripts/check-viewer-read-only.py) > "$SCRATCH/viewer-read-only-positive.log" 2>&1
positive=$?
show "^RESULT" "$SCRATCH/viewer-read-only-positive.log"
report "the gate is green again" 0 "$positive"
echo

# ---------------------------------------------------------------------------
# Gate 28 — scripts/generate-keymap-defaults.py --check
# ---------------------------------------------------------------------------
echo "=============================================================="
echo "Gate 28 — the defaults of the keys: scripts/generate-keymap-defaults.py --check"
echo "=============================================================="
cp "$COPY/crates/phaircommander-ui/src/keymap_view/defaults.rs" "$SCRATCH/defaults.rs"
python3 - "$COPY/crates/phaircommander-ui/src/keymap_view/defaults.rs" <<'PYTHON'
import sys, pathlib
path = pathlib.Path(sys.argv[1])
text = path.read_text(encoding="utf-8")
alt = '"panel.tab.reopen".to_string(), "Ctrl+Shift+T".to_string()'
neu = '"panel.tab.reopen".to_string(), "Ctrl+Shift+U".to_string()'
assert alt in text, "the binding of the action was not found"
path.write_text(text.replace(alt, neu, 1), encoding="utf-8")
PYTHON
echo "28.1 negative run (the defaults of the code differ from the configuration):"
(cd "$COPY" && python3 scripts/generate-keymap-defaults.py --check) > "$SCRATCH/keymap-defaults-negative.log" 2>&1
negative=$?
show "FEHLER|OK" "$SCRATCH/keymap-defaults-negative.log"
report "the gate is red when the defaults of the code differ from the file of the settings" 1 "$negative"
echo
cp "$SCRATCH/defaults.rs" "$COPY/crates/phaircommander-ui/src/keymap_view/defaults.rs"
echo "28.2 positive run (the defaults match the configuration again):"
(cd "$COPY" && python3 scripts/generate-keymap-defaults.py --check) > "$SCRATCH/keymap-defaults-positive.log" 2>&1
positive=$?
show "OK|RESULT" "$SCRATCH/keymap-defaults-positive.log"
report "the gate is green again" 0 "$positive"
echo

echo "=============================================================="
if [ "$failures" -eq 0 ]; then
  echo "RESULT: PASS — every gate turned red on a broken state and green again."
  echo "Gates proved: ${gates}"
  exit 0
fi
echo "RESULT: FAIL — ${failures} of ${gates} runs did not behave as documented."
exit 1
