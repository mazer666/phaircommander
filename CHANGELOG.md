# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

The milestone column follows the roadmap of the binding specification,
[`docs/REQUIREMENTS.md`](docs/REQUIREMENTS.md).

---

## [Unreleased]

### Added

- **The about dialog of the application** — the new action `app.about` opens a window that names the version of
  the program and the formats that it really opens. The lists come from the enumerations of the viewer crate and
  of the archive crate and not from a list that was written by hand, so the dialog cannot name a format that the
  application cannot open. The binding is `Ctrl+Shift+A` in the keyboard context, and the action palette reaches
  the dialog in the four other contexts. The test `the_about_dialog_names_the_formats` proves that the dialog
  names every format of the enumerations and nothing else (FR-60, AC-M2-15).
- **The gate that the viewer writes nothing** — `scripts/check-viewer-read-only.py` reads every source file of
  the crate of the viewer and names every write path. The test modules are left alone, because the tests of the
  crate write their own files. The gate stands in the collection of the consistency gates and therefore runs in
  every job of the matrix, and its negative case proves that it turns red on a write path (FR-59, AC-M1-36).
- **The gate that the defaults of the keys are not stale** — the generator `scripts/generate-keymap-defaults.py`
  could prove that already with `--check`, and no gate used the flag. The check stands now beside the other gates
  of the consistency, and the negative run breaks the generated file to prove that the gate has teeth.
- **The time of the start-up and the memory in the idle state are measured** — the tests `the_start_is_fast` and
  `the_memory_in_the_idle_state_is_small` in the application measure the running program: the five warm runs of the
  start need less than 110 ms on the machine of the developer, and the resident memory in the idle state is
  32 256 kB. The measurement with the window on a macOS machine stays open (NFR-04, NFR-05, AC-M2-29, AC-M2-30).
- **The archives that the crate writes are proven** — the test `archives_can_be_created` writes an archive in
  every format that the crate can write, reads it again and compares the entries and their content. It writes a
  ZIP file with a password as well, and proves that the reader refuses it instead of handing out something that is
  not the content of the entry. The reading of an encrypted archive with the password is not implemented yet
  (FR-68, AC-M1-40).

- **The program that can be watched without a screen** — the desktop build starts in its headless run
  (`--headless`): it builds the same surface as the window, draws one frame without a display server, announces
  itself with the line `ready` and waits for the end of the input. The window and the headless run are the same
  program — the same composition root, the same configuration, the same rules (AC-M0-02, AC-M2-39, AC-M2-40,
  AC-M2-41).
- **Four tests of the running program** — `process_start`, `the_start_opens_no_socket`,
  `the_process_never_asks_for_elevation` and `every_write_is_inside_the_configuration_directory` in the
  application. They look at the running process: the sockets it opens, the user it runs under, the words with
  which it asks for something and the files it writes. The test of the sockets counts them on Linux through
  `/proc` and proves from the sources on every platform that the program knows no socket at all.
- **The rules of the security section are proven to be switched off** — the test
  `a_switched_off_rule_is_never_executed` in the crate of the operations proves that a rule whose switch is off
  is not executed at all: the copy compares no checksum, and a symbolic link stays a link. The test
  `the_switches_of_the_user_reach_the_copy` in the application proves the second half — that the switches of the
  file of the settings reach the copy, the viewer and the listing (AC-M2-44).
- **The browsing of an archive is proven** — the test `archive_browsing` in the application lists the three
  entries of a ZIP file, takes one entry out of it and proves that the archive on the disk stayed the way it was
  (AC-M1-34). The test lives in the application and not in the crate of the viewer, because no crate below
  `crates/` may depend on a sibling.

- **The order of the entries and the columns of the file list** — the section `[panels]` of the
  configuration file carries three new settings: `sort` (the property the entries are ordered by),
  `sort_direction` (`ascending` or `descending`) and `columns` (the columns of the list, in the
  order they are shown). The configuration crate knows them as typed values, so a name that does
  not exist is refused with the name of the field in the message, and the composition root hands
  the order and the columns to both panels. The column set was a decision of the user since FR-17
  and the order of the entries since FR-18, and both had nowhere to be written down.
- **The tab that was closed comes back** — the panel keeps the tabs that were closed, and the new
  action `panel.tab.reopen` opens the one that was closed last, with its path, its order, its
  view, its cursor, its marks and its filter. The binding is `Ctrl+Shift+T` in the keyboard
  context — the convention of the browser — and the action palette reaches it on the finger, on
  the remote control and on the gamepad. The catalogue of the actions carries 53 entries now, and
  all five contexts reach all of them (FR-12).
- **Three tests of the tabs and of the settings** — `sort_order_is_remembered` and
  `each_tab_keeps_its_state` in the crate of the interface and `column_set` in the crate of the
  configuration. They close the criteria AC-M1-04 and AC-M2-02 and carry the automated part of
  AC-M1-03; the manual part of AC-M1-03 needs a machine with a display.
- **The pipeline of the seventh round** — the run `50401500662` on the commit `fcad57b` ended with
  **12 of 12 jobs green**: Linux, macOS, Windows, FreeBSD, NetBSD, Android, iOS, the three cross
  builds, the performance and the night run.

- **The action palette in every context** — `config/keymap.toml` binds the action `palette.open` in the keyboard with
  `F1`, in the pointer with `F1`, in the touch context with the swipe upwards, in the remote control and in the
  gamepad with the `Menu` key. The five contexts carry the same 52 actions now, and the gate of the bindings
  holds them to it: an action that exists in one context only makes the gate red (FR-101).
- **Two tests of the binding table** — `every_context_binds_the_same_actions` in the crate of the bindings and
  `the_same_action_runs_the_same_command_in_every_context` in the crate of the interface. The first compares the
  action sets of the five contexts of the shipped catalogue, the second resolves the binding of every action in
  every context and finds the same command. They close the criterion AC-M1-43.

- **The counters of the reports of the cue** — a job carries the number of the reports that the queue
  passed on and the number of the reports that the queue dropped, and the state of the job carries
  them too. The limit of ten reports per second is now visible instead of being a rule in a comment
  (NFR-09b).
- **Four integration tests of the queue** — `the_job_cue_update_rate`,
  `the_interface_thread_is_not_blocked`, `no_operation_blocks_the_interface` and
  `operations_target_the_active_panel` in `crates/phaircommander-ops/tests/`. They close the criteria
  AC-M1-46, AC-M1-06, AC-M1-44 and AC-M1-02 (FR-16, FR-21, NFR-09, NFR-09b).

- **The size of an image** — `crates/phaircommander-viewer/src/image/dimensions.rs`. The viewer
  reads the width and the height out of the head of the file, and every format keeps them in its own
  place: the PNG in the block of the head, the GIF in two bytes each, the bitmap in two different
  headers, the JPEG in a marker that may lie anywhere in the head, the WebP in its first block, the
  TIFF in a list of tags that may stand in either of the two byte orders.
- **The format of the TIFF** — the viewer recognises it now, in both of its byte orders, and the
  preview of the desktop carries it to the drawing with the extension `tif`.
- **The test of the image formats** — `image_formats` in `crates/phaircommander-viewer/tests/`. It
  opens one file per format (PNG, JPEG, GIF, BMP, WebP, TIFF), asserts the detected format and the
  size of the picture. The six pictures live under `tests/fixtures/` and came with the repository.
  It closes the criterion AC-M1-33.

- **The profile system of the interface** — `crates/phaircommander-config/src/profile.rs` and
  `crates/phaircommander-config/src/profile/resolve.rs`. A profile is read from a TOML document,
  it decides about the areas of the surface, about the commands and about single commands, and it
  can carry an override for one platform. The resolution writes the order of the specification
  (section 7.3) down as code: the built-in default of the active context, then the profile, then
  the per-command overrides of that profile, then the per-platform override. A profile is written
  back as a document, so that it can be shared, and the document carries no path and no
  credential (FR-142, FR-143, FR-144, FR-145).
- **Two integration tests of the profile** — `profile_per_platform_and_context` and
  `profile_round_trip` in `crates/phaircommander-config/tests/`. They close the criteria
  AC-M2-22 and AC-M2-24.
- **The metadata view of the viewer** — `crates/phaircommander-viewer/src/metadata.rs`. It reports
  the size in bytes, the kind of the content, the moment of the last change and the checksum of
  the file. The checksum is a SHA-256, the value that `sha256sum` and `shasum -a 256` compute for
  the same file, so that a user can compare it with a value from somewhere else (FR-55).
- **The test of the metadata view** — `metadata` in `crates/phaircommander-viewer/tests/`. It
  closes the criterion AC-M1-35 and it compares the checksum of the product with the value that
  the tool of the system computes for the same content.
- **Four tests of the localisation** — `a_missing_key_in_german_falls_back_to_the_english_text`,
  `a_missing_key_in_every_catalogue_answers_with_the_key_itself` and
  `a_missing_key_never_empties_the_label_and_never_panics` in the crate of the localisation, and
  `locale_format_follows_the_locale_and_not_the_build_machine` in the crate of the formats. The
  crate can build a catalogue out of a source now, so that the fallback to English can be proven
  with a catalogue that really lacks a key. They close the criteria AC-M2b-04 and AC-M2b-05
  (FR-122, FR-123).
- **Nine integration tests of the configuration, of the operations and of the surface** —
  `copy_mode_defaults`, `the_security_rules_are_configurable`,
  `the_corporate_profile_enables_every_rule` and `the_three_guarantees_cannot_be_switched_off`
  in the crate of the configuration, `basic_operations`, `rename_is_atomic_per_selection` and
  `directory_comparison` in the crate of the operations, and `contrast_ratios` and
  `job_cue_shows_the_state` in the crate of the interface. They close the criteria AC-M1-09,
  AC-M2-34, AC-M2-42, AC-M2-43, AC-M2-45, AC-M2-12 and AC-M2-17, and they carry AC-M1-05 and
  AC-M1-11 on a measured half (FR-20, FR-22b, FR-22g, FR-41, FR-79, NFR-11, NFR-29, NFR-30,
  NFR-32).
- **The cue of the job carries the bytes and the item that is working** — the row of the list of
  the surface knows the number of the bytes that are done, the number of the bytes that have to
  be done and the name of the item the job is working on (FR-22g).
- **Five integration tests of the queue of the jobs** in
  `crates/phaircommander-ops/tests/` — `queued_job_is_editable`,
  `running_job_can_be_paused_and_cancelled`, `job_reports_progress_and_can_be_cancelled`,
  `a_job_collects_its_errors` and `failed_items_are_retried_on_their_own`. They close the
  criteria AC-M1-13, AC-M1-14, AC-M1-16, AC-M1-17 and AC-M2-09, and they carry the
  helpers of the tests of the crate in `crates/phaircommander-ops/tests/common/mod.rs` —
  among them a file system that releases the items one by one, so that a test can see a
  job while it runs (FR-22i, FR-22j, FR-24, FR-25, FR-22k).
- **The benchmark of the throughput of the checksum of the archive** in
  `crates/phaircommander-archive/benches/checksum_throughput.rs` — it measures the checksum
  of the archive adapter and fails when it is slower than 500 MB/s. The benchmark measures the
  plain algorithm in the same run and asserts that the plain algorithm stays *below* the
  threshold, so that the threshold is a gate and not a number (FR-71, AC-M2-16).
- **The test of the integrity check of an archive** in
  `crates/phaircommander-archive/tests/archive_integrity.rs` — it writes an archive, checks
  it, damages one entry and checks it again. The intact archive reports nothing, and the
  damaged one names the entry that differs (FR-71, AC-M2-16).
- **The benchmark of the throughput of the copy** in
  `apps/phaircommander-desktop/benches/sequential_copy.rs` — it measures the copy of the
  product against the reading and the writing of the same volume on the same medium, and it
  fails when the factor falls below 0.80 (NFR-06, AC-M2-31).
- **The benchmark of the listing of an archive** in `benches/archive_listing.rs` — it measures
  the listing of an archive of 5,000 entries and fails when the time is above 500 ms
  (NFR-08, AC-M2-32).
- **The gate of the thresholds of the benchmarks** in
  `scripts/check-benchmark-thresholds.py` — every benchmark of the project names a threshold
  and checks the measurement against it. A benchmark that only prints a number holds no
  gate, and nothing proved that the benchmarks of the project held one.
- **The release plan** in [`docs/ROADMAP.md`](docs/ROADMAP.md) — the schedule that
  triggers the shipping of the binaries:
  - The releases **Alpha 1** (0.1.0-alpha.1) through **Release 1.0** (1.0.0), each with the
    version, the milestone that triggers it and the platforms it ships for.
  - The conditions **T-01 to T-15** that have to hold before a release is built, measured and
    signed: the acceptance of the milestone, the common rules R-01 to R-22, the tests, the
    version in one place, the checksums, the signature, the notarisation for macOS, the
    Authenticode signature for Windows, the store approval, the release notes, the
    documentation, the security rules, the build on the target platform and the absence of
    telemetry, advertising and account obligations.
  - The path of every platform into the hands of the user: the website for macOS, Windows, Linux
    and BSD, the Play Store for Android, Fire TV and Google TV, the App Store for iPadOS and the
    Meta Horizon Store for the Quest.
- **The milestone M2b for the internationalisation** — the languages are a milestone of their
  own, between M2 and M3:
  - The requirements FR-120 to FR-126 now point to M2b in the specification and in the
    catalogue [`docs/REQUIREMENTS-IDS.md`](docs/REQUIREMENTS-IDS.md).
  - The acceptance criteria AC-M2b-01 to AC-M2b-08 in
    [`docs/ACCEPTANCE-CRITERIA.md`](docs/ACCEPTANCE-CRITERIA.md) name the gate that compares the
    key sets, the fallback chain, the localised formats, the runtime change and the third
    language.
  - The reasoning: the completeness of the languages is a property of the product and not a
    detail of the presentation. A release that is only half translated is worse than a release
    in one language, and that has to be decided at the level of the milestone.

- **Project documentation for M0** — the documentation set that completes the
  foundation milestone:
  - [`README.md`](README.md) — the landing page: status, the three product rules, the
    feature overview, the quickstart, the first ten keys and the five input contexts.
  - [`docs/KEYMAP.md`](docs/KEYMAP.md) — the complete binding reference with default,
    context, platform variant and note for every action, plus the procedure for
    changing a binding.
  - [`docs/glossary.md`](docs/glossary.md) — twenty terms that carry a specific
    meaning in this project, German and English.
  - [`docs/user-guide/`](docs/user-guide/) — the task-oriented guide in German and
    English: *getting started* and *multiple rename*, including the serial-episode
    walkthrough.
  - [`docs/architecture/README.md`](docs/architecture/README.md) — the layers, the
    crate boundaries and the extension points.
  - [`docs/WHERE_TO_CHANGE.md`](docs/WHERE_TO_CHANGE.md) — "which file do I touch for
    which feature?", indexed by topic, file, crate and instruction.
  - [`docs/REQUIREMENTS-IDS.md`](docs/REQUIREMENTS-IDS.md) — the requirement
    catalogue with stable identifiers, milestone, priority and verification method.
  - [`docs/ACCEPTANCE-CRITERIA.md`](docs/ACCEPTANCE-CRITERIA.md) — the acceptance
    criteria per milestone and per requirement identifier.
  - [`docs/security/THREAT_MODEL.md`](docs/security/THREAT_MODEL.md) — the threat
    model with the hardening rules, their negative tests and the residual risks.
  - [`docs/templates/M0-ACCEPTANCE.md`](docs/templates/M0-ACCEPTANCE.md) — the
    template for an acceptance document.
  - [`SECURITY.md`](SECURITY.md), [`PRIVACY.md`](PRIVACY.md),
    [`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md), [`CONTRIBUTING.md`](CONTRIBUTING.md)
    and [`AGENTS.md`](AGENTS.md) — the governance documents.
- **Repository check scripts** — link check, file-size check, telemetry check,
  requirement-identifier check and configuration-schema check under
  [`scripts/`](scripts/).

### Fixed

- **A test of the queue raced with the worker** — the tests `the_destination_of_a_job_can_be_changed_while_it_waits`
  and `the_priority_of_a_job_can_be_changed_while_it_waits` built the queue with one worker and
  then changed the job. A change is only allowed while the job waits, and the worker had carried
  the job out on a fast machine — the night run of the pipeline caught it. The queue of those
  tests now gets no worker at all, so that the job waits for sure (FR-22k).

- **The empty key produced an empty label** — the lookup answered a key that no catalogue knows
  with the key itself, and the empty key is the empty text. A label that is empty cannot be
  diagnosed, so the lookup answers the empty key with a question mark now (FR-122).
- **A move with a selection moved nothing** — the executor removed the source of a move only
  when the job carried no restriction, and every job of the application carries one. The items of
  the selection go into the trash now, and the whole directory when the job is not limited
  (FR-20).
- **The conflict policy of a job was lost when the job started** — the queue wrote the
  change of the policy into the history of the job and nowhere else, so the copy of the
  job ran with the policy of the moment it was created. The job carries the policy now,
  the snapshot shows it, and the execution works with it (FR-22i).
- **The rate and the estimate of the rest of a job never reached the interface** — the
  fields were in the progress of the job, but the sink of the queue did not write them
  into the snapshot. The cue of the job shows the bytes per second and the seconds that
  are left (FR-24, FR-22g).
- **The pipeline builds with the lock of the versions** — every build, every test run and
  every measurement of the pipeline carries the flag `--locked`, so that no dependency is
  resolved anew in a job (NFR-21, AC-M0-13).
- **The gate of the copy measured the machine and not the copy.** The benchmark of the sequential
  copy took the median of the factors of the nine rounds, and the rounds alternate their order —
  the raw copy pays for the writeback of its neighbour in every second round. The median sat on
  the seam between two distributions and flipped with every change of the number of the rounds:
  the pipeline measured 0.789 in one run and 1.008 in the next, with the same code and the same
  threshold. The factor is the quotient of the median of the durations of the one path and the
  median of the durations of the other path now. The benchmark measures a copy that moves the
  volume of the file three times over the medium as well — it stands at 0.33, and the threshold
  of 0.80 has teeth.
- **The checksum of the archive is eleven times faster.** The archive crate carries its own
  CRC-32 — a crate below `crates/` may not depend on a sibling crate — and that
  implementation was the bitwise one: eight shifts per byte and 184 MB/s. It sits in the hot
  path of the integrity check of FR-71, which computes the checksum of every entry it reads.
  The checksum consumes sixteen bytes at a time now and reaches 2 108 MB/s. The value of the
  checksum is unchanged: the test vector `123456789` is still `0xCBF43926`.
- **The build for NetBSD links again.** The sysroot of the cross container carried only the linker
  symlink of the library `libexecinfo`, not the library itself, and the shared object that the C
  library of `sevenz-rust2` builds is linked against it. The script
  `scripts/prepare-netbsd-sysroot.sh` takes the library from the base set of NetBSD and gives it
  to the container.
- **The checksum of the product is five times faster.** The CRC-32 of the core crate consumed
  one table lookup per byte and reached 390 MB/s — slower than the medium that carries the
  copy, and the verified copy computes the checksum twice over the whole volume. The checksum
  consumes sixteen bytes at a time now and reaches 2 100 MB/s. The value of the checksum is
  unchanged: the test vector `123456789` is still `0xCBF43926`. The benchmark
  `benches/checksum_throughput.rs` holds a gate at 1 000 MB/s.
- **A withdrawn crate left the tree.** `owned_ttf_parser 0.25.1` was withdrawn by its author and the
  tree kept it. `ab_glyph 0.2.33` and `owned_ttf_parser 0.25.3` replaced it; the check of the
  advisories says ok again.
- **The copy of the product reads every source only once.** The plain copy of the file system of
  the host machine called the copy of the system and computed the checksum of the source in a
  second pass over the file, and the copy reached 45 % of the bandwidth of the medium. The
  interface of the file system separates the two now: `copy_file` copies without a checksum,
  `copy_file_checked` computes the checksum over the blocks that go to the target.
- **Two files crossed the hard limit of nine hundred lines.** The name of the crates carries two
  letters more than before, and the formatter wraps the lines that grew too wide. The shell of
  the interface is now the state and the drawing, and the dispatch of the actions lives in
  `app/dispatch.rs`; the extraction of the archive is now the engine, with the place where a file
  may be written in `extract/target.rs` and the writing of the entries in `extract/writing.rs`.
- **The archive of the product compiles on Windows again.** The descriptor of the
  destination directory and the file of the write stood without their guard, and the
  crate of the archive did not compile for Windows at all. Windows opens the file and
  creates the directories over the path now, and refuses a symbolic link there as well.
- **The test of the path traversal writes no longer into a real system file.** The test
  that proves that the attack is real wrote "/etc/passwd" with the unhardened
  extraction. As the user "root" it overwrote the password file of the system, and as
  an ordinary user the test failed because the write was refused. The attack of the test
  carries an absolute path inside the temporary directory of the test now.
- **The job of the performance names the benchmarks one by one.** The flag `--benches`
  takes the library of a crate with it, and the test harness of the library does not know
  the option `--output-format` and refused it.
- **The night run installs the fuzzer.** `cargo fuzz` is a command of its own, and it was
  missing on the fresh machine of the night.
- **The cross build of the mobile targets builds the crate of the phone.** The whole
  workspace was built for a phone, and the backend of the Wayland of the desktop does not
  compile for one.
- **The table of the acceptance holds no broken row, and the gate that watches it says so.**
  Two rows of the table had five columns instead of six, and the gate read only the rows
  with six columns — it reported that the identifiers are unique while one of them stood
  three times in the file. The gate reports such a row now.
- **The job on Windows runs the gates of the project in bash.** The standard shell of
  GitHub is PowerShell on Windows, and PowerShell knows the variables of the environment not
  as variables (`"$CARGO_DENY_VERSION"` was empty in it) and does not run the shell scripts
  of the project. The job on Windows ended with the message that no version was given to the
  flag `--version` of cargo — and the gates before it had run in a shell that does not exist
  on the machine. Every job names its shell now (`defaults.run.shell`), and the gate of the
  pipeline `scripts/check-workflow.py` knows a fourth rule: the shell of the job.

- **The modules of the project carry their head.** NFR-17a asks every module to name in
  its head what it owns (`WHAT:`), why it exists (`WHY:`) and where its boundary lies
  (`BOUNDARY:` or `EXAMPLE:`). The script that measures it did not exist, and the criterion
  of the acceptance said so. It exists now: `scripts/check-module-headers.py` reads all 262
  module files of the workspace and names every file whose head is incomplete. Eighteen files
  were incomplete — the test modules among them — and all of them carry the three parts now.
  The gate stands in the collection of the consistency gates and therefore runs in every job of
  the matrix.
- **The generator of the bindings writes the example with the file and formats it afterwards.**
  A generated file that the formatter would change is a deviation of the formatting in the next
  build of the pipeline; the generator therefore calls the formatter itself, and the line of the
  licence is written with the file again.

- **The architecture document describes the workspace — and a gate proves it.** NFR-17c asks that every crate of the workspace appears in a diagram of `docs/ARCHITECTURE.md` and that every relation of the manifests appears in a diagram. The script that compares the two did not exist, and the criterion of the acceptance said so. It exists now: `scripts/check-architecture-diagram.py` holds the document to three rules. The document needed work with it: the mobile bridge and the package of the integration tests stood in no diagram, and the module table of the modules named no relation at all — it carries a column "May use" now, and it names every relation that the manifests declare. The gate stands in the collection of the consistency gates.

### Changed

- **The tree of the dependencies holds no copyleft crate** — the configuration of the licences allowed the
  licence MPL-2.0 on purpose, because the crate `dirs` came with the crate `option-ext`. Section 9.6 of the
  specification excludes every copyleft dependency, and the contradiction was resolved in the direction of the
  specification: the exception was withdrawn and the dependency was removed. The crate of the platform computes
  the directories of the system itself now, so that `cargo deny check` is green with the licence forbidden
  (NFR-18, AC-M0-10).

- **The project is called PhairCommander from now on.** The owner renamed the project, and
  the name stands in the names of the crates, in the names of the directories, in the names of
  the files, in the code, in the documentation, in the pipeline, in the images, in the
  identifiers of the stores and in the repository on GitHub. The name is replaced everywhere
  at once: the crates are `phaircommander-*`, the module names are `phaircommander_*`, the
  packages of Kotlin and of Swift carry the new name, and the repository is
  `mazer666/phaircommander`. Two places keep the old name on purpose — the archive of the
  handovers of 2026 and the logs of the acceptance: both are the record of what happened on a
  day, and a record is not rewritten.
- The link check now also validates anchors against the headings of the target file.

---

## [0.1.0] - 2026-10-24

The M0 foundation: the repository builds, checks and tests itself. It is **not yet a
usable file manager** — the two panes, the file operations, the multiple rename and
the viewer arrive with M1. No release artefact has been published yet; this entry
describes the state of the repository at this date.

### Added

- **Cargo workspace** with the pinned catalogue of every external dependency, the
  pinned Rust toolchain (`rust-toolchain.toml`) and the workspace lint set that
  forbids `unsafe`, `unwrap`, `expect`, `todo!()` and `unimplemented!()`.
- **Continuous integration** — the gates of the specification: format, clippy, tests,
  crate boundaries, file sizes, licence check, advisory check, a desktop build matrix
  over Linux, macOS and Windows, cross-compilation for Android, iOS, FreeBSD and
  NetBSD, and a nightly fuzzing run.
- **Configuration** — the central configuration template with every key documented,
  the action catalogue with the key bindings per input context, and five
  multiple-rename templates (series, camera, podcast, invoice, music).
- **Core crates** — the filesystem model and the error hierarchy, the configuration
  parser with schema versioning and migration.
- **Licence check** — the `cargo-deny` configuration with a licence allow list that
  contains no copyleft, and the pinned `cargo-deny` and `cargo-audit` versions.

### Documentation

- **Requirements specification 1.1** — scope, product vision, the three product
  maxims, the input models and the five operating contexts, network and cloud access,
  the functional scope, the non-functional requirements, the system architecture, the
  platform matrix, the test and quality strategy, the project plan with its
  acceptance gates, and the decisions E1 to E9.

---

[Unreleased]: https://github.com/mazer666/phaircommander/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/mazer666/phaircommander/releases/tag/v0.1.0
