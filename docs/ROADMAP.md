# PhairCommander — Roadmap

**Status:** Living document · **Owner:** Product Manager · **Last updated:** 21.12.2026
**Binding basis:** [`REQUIREMENTS.md`](REQUIREMENTS.md) version 2.0

This document is the **roadmap and the tracking** of the project. It says which milestone comes
next, what has to be in it, and which checkpoints have to hold before it counts as reached.

The separation to the other documents is strict:

| Question | Document |
|---|---|
| What must the product be able to do? | [`REQUIREMENTS.md`](REQUIREMENTS.md) — the requirements FR-xx and NFR-xx |
| How is every detail verified? | [`ACCEPTANCE-CRITERIA.md`](ACCEPTANCE-CRITERIA.md) — 123 acceptance criteria with "How to Verify" and "Pass Condition" |
| Which requirement belongs to which milestone? | [`REQUIREMENTS-IDS.md`](REQUIREMENTS-IDS.md) — the catalogue with 154 rows |
| **How do I know where I stand?** | **this document** |
| Was a milestone accepted? | [`acceptance/`](acceptance/) — one document per milestone with the evidence |

## How this roadmap is read

Every milestone has a **checklist**. The checklist is the binding condition: a milestone counts as
reached only when every point is fulfilled **and evidenced**. A point without evidence is not
fulfilled.

The three columns of the checklist are:

| Column | Meaning |
|---|---|
| **Point** | What has to hold |
| **Evidence** | Where the evidence comes from — a test, a command, a document |
| **Status** | `open`, `in work`, `fulfilled`, `NOT RUN` (with the reason) |

The status column is maintained by hand and updated at the end of every milestone. It is the only
place where the current state stands.

## The rules that hold for every milestone

These points hold in **every** milestone, without exception. They are not negotiable and they are
checked at every acceptance.

| No. | Point | Evidence |
|---|---|---|
| R-01 | The workspace builds without an error | `cargo build --workspace --all-targets --locked` |
| R-02 | All tests run through, none is skipped | `cargo test --workspace --locked` |
| R-03 | The formatting is clean | `cargo fmt --all --check` |
| R-04 | The static analysis is without a warning | `cargo clippy --workspace --all-targets --locked -- -D warnings` |
| R-05 | No dependency with a copyleft licence | `cargo deny check` |
| R-06 | No known vulnerability in the list of dependencies | `cargo audit` |
| R-07 | The direction of the dependencies is kept | `scripts/check-crate-boundaries.sh` |
| R-08 | No source file above 600 lines (target value) respectively 900 (maximum) | `scripts/check-file-size.sh` |
| R-09 | No telemetry or analytics dependency | `scripts/check-no-telemetry.sh` |
| R-10 | No dead link in the documentation | `scripts/check-docs-links.py` |
| R-11 | The requirement identifiers of the specification and of the catalogue are identical | `scripts/check-requirement-ids.py` |
| R-12 | The action identifiers of the keymap, of the code and of the documentation are identical | `scripts/check-action-ids.py` and `scripts/check-keymap-consistency.py` |
| R-13 | The shipped configuration agrees with the schema | `scripts/check-config-schema.py` |
| R-14 | The interface profiles keep their values | `scripts/check-interface-profiles.py` |
| R-15 | Every gate proves its effect: red on a break, green after the repair | `scripts/check-gates-negative.sh` |
| R-16 | Every public function has a test | The coverage matrix of the acceptance |
| R-17 | Every hardening rule has a negative test | `tests/security/` |
| R-18 | No `unwrap()` and no `expect()` in the production code, no `unsafe` | The lints of the workspace plus Clippy |
| R-19 | Every module carries a doc comment in the WHAT/WHY/EXAMPLE style | The `missing_docs` lint |
| R-20 | The acceptance of the milestone lies under `docs/acceptance/` | The file exists, the decision is documented |
| R-21 | The state lies on `main` in GitHub | A commit on `main` |
| R-22 | The documentation of the project is English — the user guide, the glossary and the archive of the handovers are the exceptions | `scripts/check-docs-language.py` |

---

## The overview

| Milestone | Content | State |
|---|---|---|
| **M0** — Foundation | Workspace, CI, configuration, threat model, documentation | **accepted** |
| **M1** — The working file browser | File system model, job queue, rename, viewer stage 1, archives | **in review** — needs the manual protocol on a real macOS machine |
| **M2** — Maturity on macOS | Tabs, profiles, safe copy modes, layouts per context | **accepted** |
| **M2b** — Internationalisation | English and German complete, localised formatting, change of the language at run time | **in work** — the third language and the shop files are open |
| **M3** — The other desktop platforms | Windows, Linux, BSD | **accepted with two open points** — the manual protocol and the signing |
| **M4** — Android | SAF, touch context, store | **in work** — the seam of the input stands |
| **M5** — iPadOS | Document picker, bookmarks | open |
| **M6** — Remote sources | SFTP, FTP, SMB, WebDAV | open |
| **M7** — Cloud and controllers | OAuth, S3, controller context | open |
| **M8** — Television | D-pad, action palette, ten feet | open |
| **M9** — The remaining capabilities | Viewer stage 3, editor, tags, macros | open |

---

## M0 — Foundation

**Goal.** A repository that builds, checks and tests itself on three operating systems, with the
specification as the binding basis for everything that follows.

| Point | Evidence | Status |
|---|---|---|
| Cargo workspace with all crates, pinned dependencies, committed lock file | `Cargo.toml`, `Cargo.lock` | fulfilled |
| The twelve common rules R-01 to R-22 | all gates | fulfilled |
| The five CI jobs: quality, desktop matrix, cross compilation, performance, nightly run | `.github/workflows/ci.yml` | fulfilled — the file of the workflow was rejected by GitHub for a week, and the repair showed four defects that it had been hiding. The gate `scripts/check-workflow.py` watches the three rules that GitHub holds a workflow file to. |
| The versions of the tools are pinned and verified in the workflow | `ci.yml`, `docs/REQUIREMENTS.md` 5.8 | fulfilled |
| `deny.toml` allows exclusively permissive licences, no GPL and no AGPL | `deny.toml` | fulfilled |
| The configuration file with the defaults, the key bindings, the rename templates | `config/` | fulfilled |
| The threat model with the residual risk and the naming of the TOCTOU gap | `docs/security/THREAT_MODEL.md` | fulfilled |
| The negative tests for the zip slip, the symlink escape, the SUID/SGID bits and the decompression bomb | `tests/security/` | fulfilled |
| The program can be observed without a screen: the start-up opens no socket, asks for no rights and writes only into its own directory | `apps/phaircommander-desktop/src/headless.rs`, `apps/phaircommander-desktop/tests/` | fulfilled — the argument `--headless` builds the same surface as the window, draws one frame without a display server and waits; the tests `process_start`, `the_start_opens_no_socket`, `the_process_never_asks_for_elevation` and `every_write_is_inside_the_configuration_directory` look at the running process |
| The acceptance with the evidence under `docs/acceptance/logs/` | `docs/acceptance/M0-ACCEPTANCE.md` | fulfilled |

**Result.** 129 tests green, no test skipped, the conditions of the acceptance closed.

---

## M1 — The working file browser

**Goal.** A functional two-pane file browser on macOS that copies, moves, renames, views and opens
archives.

| Point | Evidence | Status |
|---|---|---|
| The twelve common rules R-01 to R-22 | all gates | in work — measured again at the end |
| The file system model with `Entry`, `EntryKind`, `Source`, `MutableSource` | `phaircommander-core` | fulfilled |
| The job queue with progress, rate, cancellation and the collection of the failures | `phaircommander-ops` | fulfilled — five integration tests stand on the criteria AC-M1-13, AC-M1-14, AC-M1-16, AC-M1-17 and AC-M2-09; the conflict policy of a job and the rate of a job were found to be lost on the way and are fixed |
| The rename engine with the placeholders, the replacing and the counter | `phaircommander-ops` | fulfilled — the tests of the rename, of the series and of the forbidden characters stand on the criteria AC-M1-19 to AC-M1-21 and AC-M1-26 to AC-M1-29 |
| The series template: the detection, the season with two and three digits, the Windows characters | `config/templates/series.toml` | fulfilled — with a test for the two-digit season |
| The jump list of the conflicts with F3 and Shift+F3 | `phaircommander-ops` | fulfilled |
| The viewer stage 1: text, hex, images, archive contents, metadata | `phaircommander-viewer` | fulfilled |
| The archive adapters for ZIP, TAR with five compressions and 7z | `phaircommander-archive` | fulfilled |
| The hardened extraction: canonicalised paths, no symlinks from archive material, no SUID/SGID bits | `phaircommander-archive`, `tests/security/` | fulfilled |
| The filtering of the current directory with the pattern language and the live count of the hits | `phaircommander-ui` | fulfilled |
| The determinism invariant of the rename, checked with a property test | `phaircommander-ops` | fulfilled |
| The viewer reads and writes nothing | `scripts/check-viewer-read-only.py` | fulfilled — the gate reads every source file of the crate of the viewer and names every write path; the test modules are left alone, because the tests write their own files. The negative run of the gate proves that it turns red on a write path |
| The property gate for the frame: 10,000 and 100,000 entries | `crates/phaircommander-ui/tests/` | fulfilled |
| The eighteen common rules of the security check, each with a negative test | `tests/security/` | fulfilled |
| The column set of the file list and the order of the entries are settings of the user | `config/defaults.toml`, `crates/phaircommander-config`, `crates/phaircommander-ui` | **fulfilled** — the section `[panels]` names the columns, the property and the direction; the tests `column_set` and `sort_order_is_remembered` stand on the criteria AC-M1-03 and AC-M1-04 |

**Open.** The acceptance of M1 exists, but it was measured while the M2 agents worked in parallel
and therefore says **"not accepted"**. It is rewritten on the quiet tree once M2 is done.

---

## M2 — Maturity on macOS

**Goal.** An application that can replace a file browser in everyday use, with an interface that
adapts itself to the context. The languages follow in **M2b**.

| Point | Evidence | Status |
|---|---|---|
| The twelve common rules R-01 to R-22 | all gates | **fulfilled** — 924 tests, 34 gates, all green |
| The tabs with a state of their own per tab, movable between the panels | `phaircommander-ui` | **fulfilled** — a tab that is closed comes back with its path, its order, its view, its cursor, its marks and its filter; the action `panel.tab.reopen` opens the one that was closed last, and the test `each_tab_keeps_its_state` stands on the criterion AC-M2-02 |
| The switch of the arrangement without a restart | `phaircommander-ui` | **fulfilled** |
| The directory tree per panel, without a recursive read | `phaircommander-ui` | **fulfilled** |
| The quick view of the marked entry | `phaircommander-ui` | **fulfilled** |
| The structurally different layouts per context | `phaircommander-ui` | **fulfilled** |
| The interface is tidy: the same distances, one dividing line, a visible focus | `phaircommander-ui` | **fulfilled** |
| The atomic copy mode: temporary file, check, rename, always clean up | `phaircommander-ops` | **fulfilled** |
| The synchronisation plan with the state per entry, without a plan no movement | `phaircommander-ops` | **fulfilled** |
| The atomic rename: all files or none | `phaircommander-ops` | **fulfilled** |
| The retry of the failed entries only | `phaircommander-ops` | **fulfilled** |
| The comparison of directories by content, date and size | `phaircommander-ops` | **fulfilled** |
| The undo, with the visible limitation | `phaircommander-ops` | **fulfilled** |
| The check of the archive without unpacking it | `phaircommander-archive` | **fulfilled** — the check computes the checksum of every entry it reads, and the checksum of the archive crate consumes sixteen bytes at a time (2 108 MB/s) |
| The interface profiles `clean` and `full` are effective, not only described | `crates/phaircommander-config/src/profile.rs`, `config/profiles/` | **fulfilled** — the crate reads a profile, resolves it in the order of the specification (section 7.3) and writes it back; the test `profile_per_platform_and_context` stands on the result |
| Every action switchable on its own: `visible`, `palette`, `hidden` | `crates/phaircommander-config/src/profile.rs`, `phaircommander-ui` | **fulfilled** — the profile carries the decision for a single command, and the test `profile_round_trip` proves that the decision survives the export and the import |
| A profile contains nothing but decisions of the surface | `scripts/check-interface-profiles.py` | **fulfilled** |
| The rules of section 9.7 are switched off as the user says: a rule whose switch is off is not executed at all | `crates/phaircommander-ops/tests/a_switched_off_rule_is_never_executed.rs`, `apps/phaircommander-desktop/tests/the_switches_of_the_user_reach_the_copy.rs` | **fulfilled** — the test of the operations proves the effect (the copy compares no checksum, the link stays a link), the test of the application proves the way there (the switches of the file of the settings reach the copy, the viewer and the listing) |
| The browsing of an archive lists the entries, takes one entry out and leaves the archive on the disk as it was | `apps/phaircommander-desktop/tests/archive_browsing.rs` | **fulfilled** — the test lists the three entries of a ZIP file, takes one entry out with its content and compares the bytes of the archive before and after the browsing |
| The time of the start-up and the memory in the idle state are measured | `apps/phaircommander-desktop/tests/the_start_is_fast.rs`, `apps/phaircommander-desktop/tests/the_memory_in_the_idle_state_is_small.rs` | **fulfilled** — the five warm runs of the start need less than 110 ms on the machine of the developer, the limit is 800 ms, and the resident memory in the idle state is 32 256 kB, the limit is 120 MB. The measurement of the window on a macOS machine stays open |
| The about dialog names the number of the formats that are really supported | `crates/phaircommander-ui/src/about.rs`, `apps/phaircommander-desktop/src/about.rs` | **in work** — the dialog exists, and the names of the formats come from the enumerations of the viewer crate and of the archive crate and not from a list that was written by hand. The test `the_about_dialog_names_the_formats` proves that the dialog names every format of the enumerations and nothing else. The count in the running window needs a machine with a display |
| The performance goals NFR-01 to NFR-08 are measured | `benches/`, `docs/acceptance/logs/` | open — NFR-01, NFR-02, NFR-03, NFR-06 and NFR-08 stand on a measured number of 15.12.2026; NFR-04, NFR-05 and NFR-07 need a macOS machine with the running application or a search over 100,000 files |

## M2b — Internationalisation

**Goal.** The interface in **two languages** — English and German — with the same quality, with
localised formatting and without a single hardcoded string in the source.

This milestone is a **state of its own** and not a part of M2, because the completeness of the
languages is a property of the product that has to be accepted separately and kept separately. A
release that is only half translated is worse than a release in one language.

| Point | Evidence | Status |
|---|---|---|
| The twelve common rules R-01 to R-22 | all gates | open — measured at the end |
| **No hardcoded text in the interface** — every visible word goes through a key | `scripts/check-i18n-hardcoded.py` | fulfilled |
| English and German are complete, with an **identical set of keys** | `scripts/check-i18n-keys.py` | fulfilled — 158 keys in three languages |
| The chain of the language lookup: requested → language chain → English → **the key itself** | `phaircommander-i18n`, a test per level | fulfilled |
| A missing key yields **never** an empty text | Test | **fulfilled** — the test `a_missing_key_in_german_falls_back_to_the_english_text` proves the fallback to English with a catalogue that really lacks a key, and the empty key produces a question mark and not an empty text |
| The language is switchable at run time, without a restart; the interface updates itself at once | Test | **fulfilled** — the actions `app.language.de`, `app.language.en` and `app.language.fr` change it while the program runs, and the choice is written into the configuration file |
| Numbers, sizes, dates and times follow the system of the language | `phaircommander-i18n`, `icu` | fulfilled |
| **A third language comes without a change of the code** — only a directory of catalogues | `locales/fr/` | fulfilled |
| The interface language and the language of the file names are independent | Test | open |
| The language files are separated by topic, so that a translator does not read the whole code | `locales/<language>/*.ftl` | fulfilled |
| The user documentation exists in both languages | `docs/user-guide/` | fulfilled |
| The screenshot and text files of the stores are at hand in both languages | `docs/guides/` | open |

**Result.** An interface that is equivalent in German and in English, in which no text is
hardcoded and in which a new language needs a single file.


---

## M3 — The other desktop platforms

**Goal.** The same application on Windows, Linux and BSD, out of the same code base.

| Point | Evidence | Status |
|---|---|---|
| The twelve common rules R-01 to R-22 | all gates | **fulfilled** — 1277 tests, 38 gates |
| The Windows port with the `longPathAware` manifest and the plain-language message on the path length | `apps/`, `docs/` | **fulfilled** — the first Windows build is the proof |
| The Linux port with the Wayland path and the fallback to X11 | `apps/` | **fulfilled** — winit decides, the decision is visible and tested |
| The FreeBSD and NetBSD builds | The CI matrix | **fulfilled** — the job of its own with the cross toolchain builds the project for both systems. The container for NetBSD carried only the linker symlink of the library `libexecinfo`, and the script `scripts/prepare-netbsd-sysroot.sh` gives it the library from the base set of NetBSD (15.12.2026). The manual test protocol on the machines themselves stays open. |
| The packaging for the three platforms | `docs/guides/` | **fulfilled** — MSIX, portable, Flatpak, AppImage, deb/rpm/PKGBUILD/APKBUILD, Ports and pkgsrc |
| The manual test protocol for the platform-specific behaviour | `docs/acceptance/` | **open** — needs a Windows and a BSD machine |
| The first real Windows build, the release signing and the notarisation | `docs/acceptance/M3-ACCEPTANCE.md` | **open** — the certificates come from the owner |

---

## M4 — Android

**Goal.** An Android version that can go into the store.

| Point | Evidence | Status |
|---|---|---|
| The twelve common rules R-01 to R-22 | all gates | open — 1754 tests, 16 consistency gates, 46 of 46 negative runs green |
| The seam of the input: keyboard, pointer, finger, remote control and gamepad bind to the same actions | `phaircommander-ui`, `config/keymap.toml` | **fulfilled** |
| The default bindings in the code, so that the file of the user only overrides them | `keymap_view/defaults.rs` | **fulfilled** |
| The Gradle project and the Rust `cdylib` | `apps/phaircommander-android/` | **fulfilled** — the project, the manifest, the Kotlin shell and the C interface of the Rust core stand; the build of the library needs the NDK of the machine that builds |
| The SAF mode without the special permission | `apps/` | **partially** — the rules of the documents and the C interface stand in the Rust core, the shell of Android reads the granted directories; the build of the package needs the NDK |
| The cross build of the mobile targets | `.github/workflows/ci.yml` | **fulfilled for the code** — the crate of the phone is checked for its target and the check is green; the link step of the shared library needs the NDK of Google and the SDK of Apple and stays the red gate of M4 and M5. The desktop program is no longer built for a phone — the backend of the Wayland does not compile for one. |
| The optional full access, declared in the Play Console and explained | `apps/`, `docs/` | open |
| The touch context with the stacked panels and the 44-point targets | `phaircommander-ui` | **fulfilled** — the panels stand below each other in the touch context, and the rows, the fields and the buttons of the bars are targets of forty-four points |
| The explanation in the first start, why the permission is needed | `apps/` | **fulfilled** — the explanation of the Kotlin shell says what the permission reaches and what happens without it |

---

## M5 — iPadOS

**Goal.** An iPadOS version for the App Store.

| Point | Evidence | Status |
|---|---|---|
| The twelve common rules R-01 to R-22 | all gates | open |
| The Xcode project and the Rust `cdylib` | `apps/phaircommander-ios/` | **partially** — the Swift package, the shell and the C interface of the core stand; the build of the package needs the toolchain of Xcode |
| The document picker with the granted roots | `apps/` | **partially** — the bookmarks of the released directories and the access of the permission stand in the Swift shell |
| The security-scoped bookmarks that survive a restart | `apps/` | **fulfilled** — the bookmarks are written into the directory of the application and read again when it starts |
| The split view instead of the pair of windows | `phaircommander-ui` | open |
| The handling of a revoked permission, without a crash | `apps/`, test | **fulfilled** — the shell asks before it reads and says that the permission is gone |
| The limitation is stated in the document, not hidden | `docs/` | open |

---

## M6 — Remote sources

**Goal.** Remote sources behave like local directories.

| Point | Evidence | Status |
|---|---|---|
| The twelve common rules R-01 to R-22 | all gates | open |
| SFTP, FTP, SMB and WebDAV behind the same interface | `phaircommander-remote` | open |
| The WebDAV client written by the project, without a copyleft dependency | `phaircommander-remote` | open |
| SMB 1 and NTLMv1 are not implemented | `phaircommander-remote`, negative test | open |
| SMB signing and SMB 3 transport encryption are required where the server can do them | `phaircommander-remote`, integration test | open |
| Every network operation has a time limit | `phaircommander-remote`, test | open |
| The size of the answer is bounded independently of the announced size, by a reading budget that the user sets | `phaircommander-remote`, test | open |
| The credentials lie in the key ring | `phaircommander-remote` | open |
| The protocols name no user, no server and no IP address | `phaircommander-remote`, test | open |
| The synchronisation and the search in the content | `phaircommander-ops` | open |

---

## M7 — Cloud and controllers

**Goal.** Cloud access without a server of ours, and the operation with a controller.

| Point | Evidence | Status |
|---|---|---|
| The twelve common rules R-01 to R-22 | all gates | open |
| The OAuth 2.0 sign-in directly at the provider, without a detour | `phaircommander-remote` | open |
| S3-compatible targets | `phaircommander-remote` | open |
| No server of ours, no data processing of our own | Architecture review | open |
| The `controller` context on the Android version | `phaircommander-ui` | open |
| The connection of the controller on the desktop | `phaircommander-ui` | open |

---

## M8 — Television

**Goal.** A Fire TV and Google TV version that passes the review of the store.

| Point | Evidence | Status |
|---|---|---|
| The twelve common rules R-01 to R-22 | all gates | open |
| The `dpad` context with the action palette | `phaircommander-ui` | open |
| One panel visible, the second one as an overlay | `phaircommander-ui` | open |
| The ten-foot layout with a large type and a strong focus frame | `phaircommander-ui` | open |
| The Leanback manifest with the banner and without the demand of a touch screen | `apps/` | open |
| **Every action is reachable in the `dpad` context** — checked by the reachability protocol | `docs/acceptance/` | open |
| The back button goes back and leaves the application without a loop | Test | open |
| The application does not depend on a menu key of the remote control | Test | open |

---

## M9 — The remaining capabilities

**Goal.** The extensions of the scope of functions.

| Point | Evidence | Status |
|---|---|---|
| The twelve common rules R-01 to R-22 | all gates | open |
| The viewer stage 3: audio, video, metadata, still frame | `phaircommander-viewer` | open |
| The text editor with the highlighting of the syntax | `phaircommander-viewer` | open |
| The tags on files and directories | `phaircommander-viewer` | open |
| The macros | `phaircommander-ops` | open |
| Everything is documented in both languages | `docs/user-guide/` | open |

### Which milestone triggers which release

| Milestone completed | Release | The platforms that ship with this release |
|---|---|---|
| M1 | **Alpha 1** (0.1.0-alpha.1) | macOS (Apple Silicon, Intel) |
| M2 | **Alpha 2** (0.1.0-alpha.2) | macOS — the interface ripens, the platform stays |
| M2b | **Beta 1** (0.2.0-beta.1) | macOS — **both languages complete** |
| M3 | **Beta 2** (0.2.0-beta.2) | in addition Linux (x86_64, aarch64), Windows (with the packages and the portable variant), FreeBSD and NetBSD |
| M4 and M5 | **Beta 3** (0.3.0-beta.3) | in addition Android and iPadOS from the stores |
| M6 and M7 | **Beta 4** (0.3.0-beta.4) | in addition the network sources, the cloud access, the controller context |
| M8 | **Beta 5** (0.3.0-beta.5) | in addition Fire TV and Google TV |
| M9 | **Release 1.0** (1.0.0) | all six platforms, all the ways above |

**A milestone triggers a release, but a release is not automatically due.** The checklist "What
triggers a release" with the conditions T-01 to T-15 applies in addition. If one of them is
missing, the release is **postponed** and not shipped incomplete.

---

## The releases

A **release** is not the same as a milestone. The milestone is the work, the release is the
**shipped binary** for certain platforms. Both belong together, but they are not identical: a
milestone can be completed without a release being shipped — for example because the signing
certificates do not exist yet.

The sequence of the versions follows the proven rule: `0.x` is the work on the product, `1.0` is the
release that somebody uses in everyday life.

| Release | Version | Trigger | Platforms | What is shipped |
|---|---|---|---|---|
| **Alpha 1** | 0.1.0-alpha.1 | The end of M1 | macOS (Apple Silicon, Intel) | The first runnable application: browse, copy, rename, view, open archives. Expressly **alpha**: errors are to be expected |
| **Alpha 2** | 0.1.0-alpha.2 | The end of M2 | macOS | Tabs, profiles, safe copy modes, the interface in both layouts |
| **Beta 1** | 0.2.0-beta.1 | The end of M2b | macOS | **Both languages complete**, the interface is usable on a real day, no data loss |
| **Beta 2** | 0.2.0-beta.2 | The end of M3 | macOS, Linux (x86_64, aarch64), Windows, FreeBSD, NetBSD | All desktop platforms, the Windows packages, the portable variant |
| **Beta 3** | 0.3.0-beta.3 | The end of M4 and M5 | in addition Android and iPadOS | The mobile versions from the stores |
| **Beta 4** | 0.3.0-beta.4 | The end of M6 and M7 | in addition all of the above | The network sources and the cloud access, the controller context |
| **Beta 5** | 0.3.0-beta.5 | The end of M8 | in addition Fire TV and Google TV | The television version |
| **Release 1.0** | 1.0.0 | The end of M9 | all six platforms | The first release that somebody uses in everyday life. No alpha, no beta |

### What triggers a release

A release is **not** triggered by the end of a milestone, but by a checklist. The checklist is the
condition, and it is worked through completely at every release.

| No. | Condition | Evidence |
|---|---|---|
| T-01 | The milestone that belongs to it is accepted | `docs/acceptance/` |
| T-02 | The twelve common rules R-01 to R-22 are fulfilled | all gates |
| T-03 | All tests run through, none is skipped | `cargo test --workspace --locked` |
| T-04 | **The version is written in exactly one place** and is identical everywhere | `Cargo.toml`, `CHANGELOG.md`, all shells |
| T-05 | The version follows the rule `MAJOR.MINOR.PATCH` with `0.x` before `1.0` | `Cargo.toml` |
| T-06 | The checksums of the artefacts are computed and filed with the release | `SHA256SUMS` |
| T-07 | Every artefact is **signed** | The signature of the manufacturer |
| T-08 | On macOS the artefact is **notarised** and the ticket is attached | `notarytool`, ticket |
| T-09 | On Windows the artefact is **signed with Authenticode** | The signature of the manufacturer |
| T-10 | At the stores the submission is accepted, the review has passed | The confirmation of the store |
| T-11 | The release notes name the changes, the known limitations and the triggers | `CHANGELOG.md` |
| T-12 | The documentation describes the state of this release | `docs/user-guide/` |
| T-13 | The security rules are fulfilled, including the three guarantees that cannot be switched off | `docs/security/` |
| T-14 | The binaries are **built** on the target platform, not only on one | The artefacts of the release |
| T-15 | The artefacts carry **no** telemetry, **no** advertising and **no** demand of an account | The check script plus the visual check |

### The platforms and their ways

Every platform has its own way into the hands of the user. That decides what has to be ready
before the release.

| Platform | Way | What has to be ready before | Signature |
|---|---|---|---|
| **macOS** | Over the own website, as `.dmg` | Notarisation with the ticket, hardened runtime, the signature of the Developer ID | Apple Developer ID, notarised |
| **Windows** | Over the own website, as `.msix` and as the portable variant | The Authenticode signature; the portable variant is **one** executable without an installer | An own code-signing certificate |
| **Linux** | Over the own website, as Flatpak, AppImage and as the package of the distributions | No signature needed, but reproducible builds | None, integrity through the checksums |
| **FreeBSD, NetBSD** | Over the own website, as a package | A port package, if a port exists | None |
| **Android** | Over the Play Store | The declaration of the special permission, the privacy statement, the age rating | Play App Signing |
| **iPadOS** | Over the App Store | Privacy statement, age rating, the screenshots in both languages | Apple Developer |
| **Meta Quest** | Over the Meta Horizon Store, or as an APK from the website | The app runs as a flat panel, no immersive VR port | Meta Store |
| **Fire TV, Google TV** | Over the Play Store | The Leanback manifest, the reachability with the D-pad, the banner | Play App Signing |

### Why Linux and Windows come with Beta 2

**Decision of 25.10.2026.** The release plan originally provided for Linux with Alpha 2 and
Windows with Beta 1. That contradicts the milestone plan: the **Linux port with the Wayland
path** and the **Windows port with the manifest** are parts of **M3**. An interface that runs on
Linux without the display server, or on Windows without the path support, is not a release but
an error message with a screen.

Therefore the following holds:

- **Alpha 1 and Alpha 2** ship **macOS**. They are the ripeness of the interface, not the reach.
- **Beta 1** ships **macOS**, with both languages complete. That is the promise to the user: the
  interface speaks their language, and it loses no data.
- **Beta 2** ships **all five desktop platforms**, because M3 ports the three others.

### What a release is **not**

- **No alpha without an acceptance.** An alpha without the acceptance of the milestone is an
  uncontrolled delivery. The trigger is the milestone, not the date.
- **No release without a signature.** An unsigned binary causes the Gatekeeper warning on macOS
  and the SmartScreen warning on Windows. Both are, for a tool that the user installs on their
  company laptop, the moment in which the trust is lost.
- **No release with open security findings.** An open finding from the threat model blocks the
  release.
- **No release that promises more than the software can.** The scope of a release stands in the
  changelog, and the changelog names the known limitations.

### The version in everyday life

The applications show their version in the about dialog: application, version, commit and build
platform. The dialog of today names the application, the version and the formats that the program really opens;
the commit and the build platform come with the pipeline of the release. The configuration file carries its own `schema_version` — that is the version of the
**format** of the file, not the version of the application. The two are kept apart, because they
change at different times.


---

## The order and its reasons

The milestones are linear, because each one builds on the one before. Two decisions are made that
way on purpose:

**The core comes before the interface.** Every milestone delivers first a testable layer in the
Rust core. The interface binds itself to it. An interface function without the support of the
core is not begun.

**The milestones with a network come after the local ones.** A source that does not work is
repairable and visible. A half-finished network layer that hangs in between in M1 endangers the
core.

**The internationalisation is a milestone of its own.** It stands between M2 and M3, because the
completeness of the languages is a property of the product that has to be accepted separately.
Before M2b the interface may exist in one language only — for the development that is right, and
for a release it is wrong. The Beta 1 point of the roadmap therefore requires the completeness of
both languages, and a release that is only half translated is none.

## The decisions on the open points of the implementation

The owner has decided these points. They stand in the specification in section 14.2 "The
decisions on the open points of the implementation", and they are recorded here so that the plan
and the code cannot drift apart.

| Question | Decision | Affects |
|---|---|---|
| The reference for the series name | The directory name is the default, it is always visible and it can be overridden | M1, M2 |
| The scope of the action palette | Only the actions that are reachable in the current context are shown | M8 |
| The size limit for a network answer | A reading budget that the user sets in the settings; the default is 64 MiB, zero turns the limit off | M6 |
| The placeholder dialect in the rename dialog | Square brackets for the dialog, curly braces for the named templates | M1, M2 |
