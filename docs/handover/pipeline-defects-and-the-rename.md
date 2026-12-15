# Handover — the five defects that the repaired pipeline found, and the rename to PhairCommander

| Field | Value |
|---|---|
| Role | Lead instance (pipeline, gates, documentation) |
| Repository | `/workspace/phaircommander`, branch `main` |
| Task | The pipeline of the project was repaired and it showed five defects on the first run. They are repaired, the gates that watch them are proven, and the project is renamed to **PhairCommander** — in the crates, in the directories, in the code, in the documentation, in the pipeline and in the repository on GitHub. |
| Tools | Rust 1.99.1, stable toolchain, one cargo process at a time (`CARGO_HOME=/tmp/cargo-central`, `CARGO_TARGET_DIR=/tmp/target-central`) |

---

## 0. Summary for the lead

The repair of the workflow file (`b40f0d6` and its followers) brought the pipeline to life for the
first time since the file was rejected by GitHub. The first complete run (`48492176794`, the
commit `ec6d2fb`) showed **five defects** that the broken pipeline had been hiding:

| # | Defect | Where | State |
|---|---|---|---|
| 1 | The test of the path traversal wrote into `/etc/passwd` — as `root` it overwrote the password file of the system, as an ordinary user it failed | `tests/security/path_traversal.rs` | repaired, proven locally |
| 2 | The crate of the archive did not compile for Windows at all: the descriptor of the destination directory and the file of the write stood without their guard | `crates/phaircommander-archive/src/extract.rs` | repaired, proven by the Windows job of the pipeline |
| 3 | The job of the performance gave the arguments of the benchmark framework to the unit tests, which do not know them | `.github/workflows/ci.yml` | repaired |
| 4 | The night run had no fuzzer: `cargo fuzz` is a command of its own and was not installed | `.github/workflows/ci.yml` | repaired |
| 5 | The cross build of the mobile targets built the **desktop** program for a phone — the backend of the Wayland does not compile for iOS | `.github/workflows/ci.yml` | repaired, the two lines are green now |

A sixth defect was found in the tree of the repository and not in the pipeline: the table of the
acceptance criteria held **two broken rows** (five columns instead of six) that carried the
identifier `AC-M2-47` a third time — and the gate that watches the table read only the rows with
six columns, so it reported that the identifiers are unique. The gate reports such a row now
(section 2.4), the two rows are gone, and the evidence of the two performance criteria carries the
measured numbers of this machine.

The second part of the round is the rename. The owner renamed the project to **PhairCommander**,
with the whole name and not with a display name: the crates, the packages, the directories, the
files, the module names, the code, the documentation, the pipeline, the images, the application
identifiers of the stores and the repository on GitHub. Two places keep the old name on purpose:
the archive of the handovers of 2026 and the logs of the acceptance — both are the record of what
happened on a day, and a record is not rewritten.

---

## 1. The list of the files

| Path | Kind | What changed |
|---|---|---|
| `tests/security/path_traversal.rs` | changed | The archive of the attack carries an absolute path **inside** the temporary directory of the test, the names of the files carry the number of the process, and the test proves that nothing left the temporary directory. |
| `crates/phaircommander-archive/src/extract.rs` | changed | The descriptor of the destination and the file of the write stand behind `#[cfg(unix)]`; Windows opens the file over the path, creates the directories over the path and refuses a symbolic link there as well. |
| `.github/workflows/ci.yml` | changed | The four benchmarks are named one by one, the fuzzer is installed in the night run, and every cross target gets the crate that belongs to it. |
| `scripts/check-acceptance-ids.py` | changed | A row of the table that the gate cannot read is reported and not skipped. |
| `scripts/check-gates-negative.sh` | changed | Gate 23 breaks a row of the table on purpose and shows the gate going red and green again. |
| `docs/ACCEPTANCE-CRITERIA.md` | changed | The two broken rows are gone; the evidence of AC-M2-46 and AC-M2-47 carries the measured numbers. |
| `docs/STATUS.md` | changed | The findings 79 to 84. |
| `docs/ROADMAP.md` | changed | The row of the cross build of the mobile targets. |
| `CHANGELOG.md` | changed | The section `Fixed` and the entry of the rename. |
| `docs/acceptance/logs/bench-bulk-operations.log` | new | The measured numbers of the benchmark of the performance goals. |
| `benches/bulk_operations.rs` | changed | The number that was checked is printed, and the directory is filled before the measurement of the deletion. |
| every file of the repository | renamed | The name of the project, in every shape it takes. |
| `crates/phaircommander-ui/src/app/dispatch.rs` | **new** | The dispatch of the actions — the longest part of the shell. The name made the shell one line too long. |
| `crates/phaircommander-archive/src/extract/target.rs` | **new** | The place where a file may be written: the path of the target, the directories of the way to it, the check that the target lies inside the destination. |
| `crates/phaircommander-archive/src/extract/writing.rs` | **new** | The writing of the entries: the directory, the file, the entry that is skipped. |

---

## 2. The commands and their output

### 2.1 The test suite

```text
$ ./scripts/cargo.sh test --workspace --all-features --locked
...
1544 tests, 0 failed
```

### 2.2 The gates of the consistency

```text
$ ./scripts/check-consistency.sh
PASS  scripts/check-action-ids.py
PASS  scripts/check-api-names.py
PASS  scripts/check-dead-code.py
PASS  scripts/check-config-used.py
PASS  scripts/check-workflow.py
PASS  scripts/check-licence.py
PASS  scripts/check-commands.py
PASS  scripts/check-config-schema.py
PASS  scripts/check-docs-language.py
PASS  scripts/check-docs-links.py
PASS  scripts/check-i18n-hardcoded.py
PASS  scripts/check-i18n-keys.py
PASS  scripts/check-interface-profiles.py
PASS  scripts/check-keymap-consistency.py
PASS  scripts/check-requirement-ids.py
PASS  scripts/check-acceptance-ids.py

RESULT: PASS — alle 16 Konsistenzgates sind grün.
```

### 2.3 The static analysis

```text
$ ./scripts/cargo.sh clippy --workspace --all-targets --all-features --locked -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 2m 32s
```

### 2.4 The proof that the new check of the gate has teeth

The gate of the table of the acceptance found the two broken rows of the tree of the repository,
before they were repaired:

```text
$ python3 scripts/check-acceptance-ids.py
FAIL  every row that names a criterion has the six columns of the table
        line 157: the criterion AC-M2-47 has 5 columns and not the six of the table
        line 158: the criterion AC-M2-47 has 5 columns and not the six of the table
```

Gate 23 of `scripts/check-gates-negative.sh` repeats this on a copy of the repository.

### 2.5 The cross build of the mobile targets

```text
$ cargo check -p phaircommander-ios --target aarch64-apple-ios
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.68s
$ cargo check -p phaircommander-android --target aarch64-linux-android
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 2.02s
```

### 2.6 The two splits that the longer name forced

The name of the crates carries two letters more than before, and the formatter wraps the lines
grow too wide. Two files crossed the hard limit of nine hundred lines:

```text
$ ./scripts/check-file-size.sh
MAX   921 lines  ./crates/phaircommander-archive/src/extract.rs
RESULT: FAIL — a source file exceeds the hard limit of 900 lines. Split it.
```

The shell of the interface is now the state and the drawing, the dispatch of the actions lives in
`app/dispatch.rs`, and the extraction of the archive is now the engine, with the place where a
file may be written in `extract/target.rs` and the writing of the entries in `extract/writing.rs`.
The methods that the modules call over the border are `pub(super)` — visible in the parent module
and not outside of it.

### 2.7 The rename

The name of the project is replaced in every file of the repository, in every directory name and
every file name, and in the repository on GitHub. The verification after the rename:

```text
$ ./scripts/check-consistency.sh
RESULT: PASS — alle 16 Konsistenzgates sind grün.
$ ./scripts/cargo.sh check --workspace --all-targets --all-features --locked
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 4m 49s
```

The icons carried the old name in their metadata — the title of the SVG — while the picture
itself shows only the two panels of the product. The metadata of the five images is corrected,
and the pixels are untouched.

The repository on GitHub:

```text
$ curl -s -X PATCH ... https://api.github.com/repos/mazer666/phocommander -d '{"name":"phaircommander", ...}'
name: phaircommander
full_name: mazer666/phaircommander
$ curl -s -o /dev/null -w '%{http_code} -> %{redirect_url}' .../repos/mazer666/phocommander
301 -> https://api.github.com/repositories/1432064647
```

The old address answers with a redirect, so every link that exists keeps working.

### 2.8 What the pipeline found after the rename

The rename made the identifiers of the crates two letters longer, and the formatter wraps the
lines that grew too wide. The pipeline found it in the first step of every job — the check of the
formatting — and the file-size gate found two files over the hard limit of nine hundred lines. The
shell of the interface was split into `app.rs` and `app/dispatch.rs`, the extraction of the archive
into `extract.rs`, `extract/target.rs` and `extract/writing.rs`.

The jobs of the pipeline found eight more defects, and every one of them is a defect that the
broken pipeline had been hiding for a week:

| # | Defect | Where |
|---|---|---|
| 1 | An import that only the way of Windows uses and that nothing uses there | `extract/writing.rs` |
| 2 | A test that creates a symbolic link on the disk — Windows allows that only with a privilege that a machine of the pipeline does not have | `tests/security/extraction_hardening.rs` |
| 3 | The check of the version of the two tools read the third field of a line whose form is not the same in the two tools | `.github/workflows/ci.yml` |
| 4 | The manifest of the fuzzing carried the key "cargo-fuzz" twice — once as a flag and once as a table — and was therefore not readable | `fuzz/Cargo.toml` |
| 5 | The manifest of the fuzzing inherited from a workspace that does not hold it | `fuzz/Cargo.toml` |
| 6 | The licence check said no to the licence of the project itself: the crates were not marked as private | twelve manifests |
| 7 | Four holes in two libraries of the tree and four crates that had been withdrawn | `Cargo.lock` |
| 8 | A container stored the name of an entry with the separator of the system and not with the separator of the format | `formats/{zip,sevenz,tar}.rs` |

The eighth one was the most valuable: a ZIP written on Windows carried the name "docs\readme.md",
and a program on another system read it as one file with a strange name. The writer writes the slash
of the format on every system now, and a test reads the name out of the container and proves it.

### 2.9 The job on Windows ran the gates in the wrong shell

The run of the pipeline of the 11th of December showed one job green that was never green: the job on
Windows.

| Symptom | Cause |
|---|---|
| `error: invalid value '' for '--version <VERSION>'` | `$CARGO_DENY_VERSION` is empty in PowerShell — the standard shell of GitHub on Windows |
| The consistency gates reported nothing at all | PowerShell does not run the shell scripts of the project; the step ended without an error |

The second line is the worse one. A gate that runs in a shell that does not exist on the machine is a
gate that does not run, and a gate that does not run reports the success of a check that never happened.
The job on Windows carried the success of the consistency gates, of the crate boundaries and of the
file sizes without having run one of them.

Three things were done:

1. **Every job names its shell.** `defaults.run.shell: bash` stands in all six jobs, so that the same
   command means the same thing on Linux, on macOS and on Windows.
2. **The rule belongs to the gate of the pipeline.** `scripts/check-workflow.py` knows four rules now;
   the fourth one is the shell of the job, and it names the job and the line that carries the defect.
3. **The rule has teeth.** The negative test of the gates removes the shell from a job, shows the gate
   going red, puts the shell back and shows the gate going green again.

The lesson is the same as the one of the licence check: *a check that fails for a reason of its
environment is a check that does not run* — and a check that cannot run at all is worse, because it
reports the success.

---

## 3. What was deliberately not done

- **The link step of the mobile targets is still open.** A shared library of iOS needs the SDK of
  Apple, a shared library of Android needs the NDK of Google, and neither is in a container of
  Linux. The cross build therefore checks and does not link, and the pipeline says so in the
  comment of the step. The SDK and the NDK come with the milestones M4 and M5.
- **The container of NetBSD is green since the 15th of December 2026.** The link line of
  `sevenz-rust2` asked for the library `libexecinfo`, and the container carried only the linker
  symlink of it — the file the symlink points to was not copied into the image. The script
  `scripts/prepare-netbsd-sysroot.sh` takes the library from the base set of NetBSD and gives it
  to the container, and the row of the matrix is green.
- **The numbers of the performance goals are the numbers of this machine.** The listing of a
  hundred thousand files took 74.5 ms and the deletion of twenty thousand files took 355.8 ms on
  the Linux machine of the developer (`docs/acceptance/logs/bench-bulk-operations.log`). The runner
  of the pipeline is not the target platform, and the benchmark keeps its limit — a limit that is
  not measured is a limit that is not met.
- **The history of the repository keeps the old name.** The commits carry `phaircommander` in their
  messages and in their trees. A rewrite of the history was not asked for and would break every
  clone that exists.

---

## 4. What is still open

- The **Windows job** of the pipeline is green since the 11th of December 2026 and it is the first
  proof of the repair of the crate of the archive. The sandbox has no SDK of Microsoft, so the proof
  belongs to the pipeline. The **job on macOS** was cancelled twice by the runner of GitHub and had
  to be asked for a third time — an event of the machine and not of the code.
- The **manual protocol of M1** on a macOS machine and the **manual protocol of M3** on a Windows
  and a BSD machine are still open — the sandbox has neither a screen nor a second system.
- The **night run** carries `continue-on-error`, because a fuzzer that finds something is a success
  of the night and not a failure of the project.
