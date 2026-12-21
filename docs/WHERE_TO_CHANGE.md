# Where to change what

The question every new contributor asks first: *which file do I touch for which
feature?*

This table is the answer. It is derived from the crate structure in
[`docs/REQUIREMENTS.md`](REQUIREMENTS.md) — that specification is the binding source,
this file is the convenient index into it.

Paths are written as code, not as links, because the crates are created milestone by
milestone. A link would be dead until the file exists; a code span stays readable in
the meantime. Files that already exist are linked.

---

## The table

| Topic | File | Crate | How to change it |
|---|---|---|---|
| Workspace manifest, shared dependency versions | `Cargo.toml` | workspace | One version per dependency, defined once at the workspace root and inherited with `workspace = true` by the crates. Do not pin a second version inside a crate. |
| Toolchain pin | `rust-toolchain.toml` | workspace | The pinned Rust version and the components (`clippy`, `rustfmt`). Bump it in one place; never with a local `rustup override`. |
| Dependency licence and advisory policy | `deny.toml` | workspace | Licence allow-list and advisory policy for `cargo-deny`, advisory database for `cargo-audit`. The tool versions are pinned because the same config is read differently by different versions. |
| Build helper tasks | `xtask/` | `xtask` | Repository-local commands: workspace checks, crate-boundary check, release helpers. Keep it a thin wrapper around `cargo` — no product logic. |
| Central configuration template | [`config/defaults.toml`](../config/defaults.toml) | — | The commented template of the single central configuration file. Every key that a user can set must appear here with an explanation. |
| Action catalogue and key bindings | [`config/keymap.toml`](../config/keymap.toml) | — | The default binding per context. Action identifiers follow the `panel.*` / `selection.*` / `app.*` scheme (for example `panel.copy`). |
| Multiple rename templates | `config/templates/` | — | One TOML file per template: `series.toml`, `camera.toml`, `podcast.toml`, `invoice.toml`, `music.toml`. A template stores the target format, the detection rule and the question of where the series name comes from. |
| Filesystem model, path types, symbols, error types | `crates/phaircommander-core/src/` | `phaircommander-core` | The foundation everything else builds on. Must stay free of UI dependencies — no egui, no window types, no platform APIs. New error variants belong in the crate's error type. |
| Configuration parser, schema versioning, migration | `crates/phaircommander-config/src/` | `phaircommander-config` | Parsing, validation and migration of the TOML file. A breaking change needs a new `schema_version` and a migration that keeps the original file as `.bak`. |
| Key resolution, platform-specific binding | `crates/phaircommander-keymap/src/` | `phaircommander-keymap` | Turning a key press into an action and back. The "primary" modifier is `Cmd` on macOS/iPadOS and `Ctrl` on Windows/Linux/BSD — that mapping lives here, nowhere else. |
| The signals of the pointer, of the finger and of the gamepad | `crates/phaircommander-ui/src/keymap_view/gesture.rs`, `crates/phaircommander-ui/src/keymap_view/controller.rs` | `phaircommander-ui` | The click, the double click, the right click, the drag, the scroll wheel, the tap, the long press, the swipe, the pinch and the buttons of the gamepad. |
| The recognition of the gestures | `crates/phaircommander-ui/src/input/pointer.rs` | `phaircommander-ui` | Turning the raw events of the interface framework into the signals above. The long press is not an event but a duration, and the frame asks once per frame. |
| The default bindings of the contexts | `crates/phaircommander-ui/src/keymap_view/defaults.rs` | `phaircommander-ui` | **Generated** from `config/keymap.toml` by `scripts/generate-keymap-defaults.py`. The file of the user overrides it. |
| The two dialects of the placeholders | `crates/phaircommander-ui/src/rename/dialect.rs` | `phaircommander-ui` | Square brackets in the dialog, curly braces in the named templates. The conversion happens at the border of the file of the templates. |
| The commands of the surface as the jobs of the waiting room | `apps/phaircommander-desktop/src/execute.rs` | `phaircommander-desktop` | The translation of the copy, the move, the deletion, the rename and the creation of a directory into the jobs that the worker carries out. |
| The commands of the surface and the reading of the directories | `apps/phaircommander-desktop/src/execute.rs`, `apps/phaircommander-desktop/src/listing.rs` | `phaircommander-desktop` | The translation of the commands of the surface into the jobs of the waiting room, and the reading of a directory into the panel. |
| The quick view of the desktop build | `apps/phaircommander-desktop/src/preview.rs` | `phaircommander-desktop` | The adapter between the reader of the viewer and the quick view of the surface. |
| The area of the viewer | `crates/phaircommander-ui/src/draw/areas.rs`, `crates/phaircommander-ui/src/surface.rs` | `phaircommander-ui` | The area below the panels that shows the file the user has opened (FR-50). |
| The character set and the hex dump of the viewer | `crates/phaircommander-viewer/src/encoding.rs`, `crates/phaircommander-viewer/src/hex.rs` | `phaircommander-viewer` | The recognition of the character set of a text (FR-51) and the hex dump of a file that is no text (FR-52). |
| The image formats that the viewer knows | `crates/phaircommander-viewer/src/image.rs` | `phaircommander-viewer` | The recognition of the format by the mark of the file — PNG, JPEG, GIF, BMP, WebP, TIFF (FR-53). |
| The about dialog and the formats that it names | `crates/phaircommander-ui/src/about.rs`, `apps/phaircommander-desktop/src/about.rs` | `phaircommander-ui`, `phaircommander-desktop` | The names of the formats come from the enumerations of the viewer crate and of the archive crate, and the composition root hands them over (FR-60). A new format belongs into the enumeration of its crate and not into a list of the dialog. |
| The browsing of the archives | `apps/phaircommander-desktop/src/archive.rs` | `phaircommander-desktop` | The entries of an archive, as the quick view shows them (FR-54). |
| The ways of copying and of synchronising | `crates/phaircommander-config/src/values.rs` | `phaircommander-config` | The default copy mode and the default synchronisation mode — the settings of the user (FR-22b). |
| The gates of the consistency | `scripts/check-consistency.sh` | — | Every gate that compares the files of the repository with each other. The script runs them all and names the one that failed. |
| The commands of the surface | `scripts/check-commands.py` | — | The gate that proves that no command of the surface leads nowhere, and that every action of the catalogue is either carried out or named as a later milestone. |
| The names of the public interface | `scripts/check-api-names.py` | — | The gate of NFR-17b: a name says what a thing is and not what it is made of. |
| The functions that nobody calls | `scripts/check-dead-code.py` | — | The gate that asks every public function of the workspace: who calls it? A function without a caller is a promise that the project does not keep. |
| The licence of the project | `scripts/check-licence.py`, `docs/adr/ADR-0007-agpl-and-the-apple-app-store.md` | — | The gate that watches that every manifest, every source file and the readme carry the licence of ADR-0007. |
| The pipeline of the project | `scripts/check-workflow.py`, `.github/workflows/ci.yml` | — | The gate that knows the three rules that GitHub holds a workflow file to. |
| The settings of the user | `scripts/check-config-used.py` | — | The gate that asks every setting of the configuration file: who reads it? A setting that nobody reads is worse than no setting. |
| The file of the named templates | `apps/phaircommander-desktop/src/rename.rs` | `phaircommander-desktop` | The store that reads and writes the file. It holds the dialect of the templates, and the dialog holds the other one. |
| Copy, move, delete, job queue | `crates/phaircommander-ops/src/` | `phaircommander-ops` | The long-running operations. Every operation runs asynchronously, reports progress with a rate and is cancellable. Symlinks are copied as symlinks and unlinked, never dereferenced or recursively deleted. |
| The names of a multiple rename | `crates/phaircommander-ops/src/template.rs` | `phaircommander-ops` | The formation of the new names: the placeholders, the search and the replacement, the counter and the series template. The formation reads no file — the size, the checksum and the time of the day come from the caller, so that the same rule always yields the same names (FR-33). |
| The dialog of the multiple rename | `crates/phaircommander-ui/src/rename/` | `phaircommander-ui` | The state of the dialog, the live preview of the new names (FR-34), the conflict jump list (FR-35) and the named templates (FR-36). The dialog reaches the engine of the names through the trait `RenameEngine` and the store of the templates through the trait `TemplateStore` — the interface crate may not depend on the crate of the operations, and the composition root hands the implementations over. |
| Archive adapters, hardened extraction | `crates/phaircommander-archive/src/` | `phaircommander-archive` | Format support and the extraction hardening: iterate over entries yourself, canonicalise every target path, check it against the destination, never create symlinks from archive material, enforce the size and entry limits. |
| Viewer registry, format adapters | `crates/phaircommander-viewer/src/` | `phaircommander-viewer` | A new viewer format is a new implementation of the viewer trait plus one registration line — no change in the core. The viewer is read-only. |
| Network sources | `crates/phaircommander-remote/src/` | `phaircommander-remote` | SFTP, FTP, SMB, WebDAV, S3. Each protocol is a *source* behind the filesystem abstraction, not a separate feature area. Credentials go to the system keychain, never into the configuration file. |
| egui user interface, panels, theme | `crates/phaircommander-ui/src/` | `phaircommander-ui` | Widgets, the two-panel layout, the tab bar, the theme. The directory content lives in a state object outside the egui context; only the visible slice is drawn. |
| UI strings and translation keys | `crates/phaircommander-ui/src/i18n/` | `phaircommander-ui` | Every visible string goes through a translation key. German and English are both fully covered; dates, numbers and sizes follow the system language. |
| Formats of the values (numbers, sizes, dates, times) | `crates/phaircommander-ui/src/format.rs` | `phaircommander-ui` | The seam between the interface and the rules of a locale. The trait `Formats` is implemented by the composition root — the interface crate may not depend on the crate of the localisation (ADR-0001, option B). The formats themselves live in `crates/phaircommander-i18n/src/format.rs`. |
| Native menu, file dialogs, trash, permissions | `platform/phaircommander-platform/src/` | `phaircommander-platform` | The OS boundary: native menu via `muda`, native dialogs via `rfd`, trash integration, permission handling per platform. Everything OS-specific that is not a window lives here. |
| Desktop binary | `apps/phaircommander-desktop/` | `phaircommander-desktop` | The macOS, Windows, Linux and BSD application. The binary wires the UI crate to the platform crate and starts the event loop. |
| Catalogue, formats and language of the desktop build | `apps/phaircommander-desktop/src/catalogue.rs`, `apps/phaircommander-desktop/src/language.rs` | `phaircommander-desktop` | The adapters between the crate of the localisation and the interface: the catalogue of the texts, the formats of a locale and the language of the running program. The language can be changed while the program runs (FR-124). |
| The adapters of the rename dialog | `apps/phaircommander-desktop/src/rename.rs`, `apps/phaircommander-desktop/src/filesystem.rs` | `phaircommander-desktop` | The engine that forms the new names (`phaircommander-ops`), the file system of the host machine and the store of the named templates. The implementations of the traits `RenameEngine` and `TemplateStore` are handed to the interface here, because the composition root is the only crate that may see the crate of the operations and the crate of the interface at the same time. |
| Android packaging | `apps/phaircommander-android/` | `phaircommander-android` | Gradle project, Rust `cdylib`, SAF mode, optional full access, touch and keyboard operation. |
| iOS packaging | `apps/phaircommander-ios/` | `phaircommander-ios` | Xcode project, document picker, security-scoped bookmarks, split view. |
| Unit tests | `crates/<crate>/tests/`, `#[cfg(test)] mod tests` | per crate | One unit test per public function, at least. Integration tests cover the crate boundaries. |
| Property tests | `crates/<crate>/tests/` | per crate | `proptest` cases for invariants that cannot be enumerated: path resolution never escapes the destination, the rename rule is deterministic, key resolution decides deterministically. |
| Fuzz targets | `crates/<crate>/fuzz/` | per crate | Archive headers, image headers, charset detection. A fuzz run belongs to the nightly CI. |
| Performance gates | `crates/<crate>/benches/` | per crate | `criterion` benchmarks. The thresholds are the values from the performance table in the specification — the benchmark asserts them. |
| UI tests | `crates/phaircommander-ui/tests/` | `phaircommander-ui` | `egui_kittest` tests for deterministic keyboard operation — no pixel comparisons. |
| Continuous integration | [`.github/workflows/ci.yml`](../.github/workflows/ci.yml) | — | The gates of the specification: format, clippy, tests, crate boundaries, file sizes, licence check, advisory check, desktop build, cross-compilation, nightly fuzzing. No gate is weakened to make it green. |
| Repository scripts | `scripts/` | — | The check scripts the CI calls: crate boundaries, file sizes, link check. Keep them small and honest — a script that always passes is worse than no script. |
| Specification | [`docs/REQUIREMENTS.md`](REQUIREMENTS.md) | — | Scope, architecture, security, performance gates, roadmap. If the code and the specification disagree, the specification is corrected first, then the code — by the owner, not silently. |
| Requirement identifiers | [`docs/REQUIREMENTS-IDS.md`](REQUIREMENTS-IDS.md) | — | The catalogue that acceptance evidence refers to. A new requirement gets an identifier; an identifier is never reused. |
| Architecture decision records | `docs/adr/` | — | Status, date, context, decision, consequences, alternatives. One ADR per decision that would be expensive to reverse. |
| Architecture overview | [`docs/architecture/README.md`](architecture/README.md) | — | The layers, the crate boundaries and the extension points. A structural change starts here. |
| User guide | [`docs/user-guide/`](user-guide/) | — | Task-oriented, German and English, one document per task area. A new screen needs a German and an English page. |
| Key binding reference | [`docs/KEYMAP.md`](KEYMAP.md) | — | The complete binding table. Change it in the same commit as the binding itself. |
| Glossary | [`docs/glossary.md`](glossary.md) | — | Terms with a specific meaning in this project, German and English. |
| Security policy | [`SECURITY.md`](../SECURITY.md) | — | Reporting path, supported versions, what a report should contain. The threat model lives in `docs/security/THREAT_MODEL.md`. |
| Privacy policy | [`PRIVACY.md`](../PRIVACY.md) | — | Which data is stored, where, how long, how to remove it. The zero-telemetry promise lives here. |
| Contribution rules | [`CONTRIBUTING.md`](../CONTRIBUTING.md), [`AGENTS.md`](../AGENTS.md) | — | The path from issue to merged pull request, and the rules that apply to automated contributions. |
| Code of conduct | [`CODE_OF_CONDUCT.md`](../CODE_OF_CONDUCT.md) | — | Contributor Covenant 2.1. Unchanged except for the contact method. |
| Changelog | [`CHANGELOG.md`](../CHANGELOG.md) | — | Keep a Changelog format. Every user-visible change gets an entry. |

---

## Finding the right crate in ten seconds

The dependency direction is fixed:

```
apps/*  →  platform/*  →  crates/*
```

Inside `crates/*` no crate may depend on a sibling crate of the same level. This is
checked mechanically — a script reads the `Cargo.toml` files and exits with code 1 on a
violation — so "it was only a small dependency" is not an argument.

Three questions decide where a change belongs:

1. **Does it need to know about pixels, widgets or events?** → `phaircommander-ui`.
2. **Does it need to know about the operating system?** → `phaircommander-platform`.
3. **Does it need to know about neither?** → the core crate it belongs to.

If a change fits none of them, it belongs in a new module inside the crate that owns
the surrounding responsibility — not in a new cross-dependency.

---

## Two recipes

### Adding a new archive format

1. Implement the archive adapter trait in `crates/phaircommander-archive/src/` — read
   and write, no extraction.
2. Register the adapter in the registry file of the same crate.
3. Add the format to the format list in `config/defaults.toml` if the user can choose
   it.
4. Add a unit test for the adapter and an integration test that extracts a real
   archive into a temporary directory.
5. Add a negative test: a crafted archive whose entry escapes the destination must be
   rejected.
6. Update the format list in `docs/REQUIREMENTS.md` if the scope of the project
   changes.

Never call `extract()` from the underlying crate. Iterate over the entries and write
them yourself — that is the whole point of the hardening.

### Adding a new viewer format

1. Implement the viewer trait in `crates/phaircommander-viewer/src/` — the result is
   read-only.
2. Register it in the registry file of the same crate.
3. Add a unit test for the detection and rendering logic.
4. If the format is parsed from untrusted bytes, add a fuzz target and a negative
   test for a malformed header.
5. Update the format table in the user guide (both languages) and the milestone
   table in `docs/REQUIREMENTS.md`.

---

## If your change is not in the table

Add it. A missing row is a documentation bug in this file — fix it in the same
commit as the change that made it necessary. The table is only useful as long as it
is complete.
