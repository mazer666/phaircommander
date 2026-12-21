# The state of the project

**Last updated:** 21.12.2026 · **State on GitHub:** see `git log` — the last commit carries the measurement

This document is the **status board**. It says where the project stands, what is running and what
comes next. The roadmap says *what* the milestones contain; this document says *how far* they are.

The source of truth for the code is the repository itself. This document describes the state of one
commit — with the commit hash in the headline.

---

## 1. The state of the milestones

| Milestone | Content | State | Evidence |
|---|---|---|---|
| **M0** — Foundation | Workspace, CI, configuration, threat model, documentation | **accepted** | `docs/acceptance/M0-ACCEPTANCE.md` |
| **M1** — The working file browser | File system model, job queue, rename, viewer stage 1, archives | **in review** — the engine and the dialog of the rename are done; open are the macOS protocol and the benchmarks | `docs/acceptance/M1-ACCEPTANCE.md` |
| **M2** — Maturity on macOS | Tabs, profiles, safe copy modes, layouts per context | **accepted** | `docs/acceptance/M2-ACCEPTANCE.md` |
| **M2b** — Internationalisation | English and German complete, localised formatting, change of the language at run time | **in work** | `docs/ACCEPTANCE-CRITERIA.md`, block M2b |
| **M3** — The other desktop platforms | Windows, Linux, BSD | **accepted with two open points** — the manual protocol and the signing | `docs/acceptance/M3-ACCEPTANCE.md` |
| **M4** — Mobile first | Pointer, finger, television, gamepad — one table of bindings, five contexts | **in work** — the input seam stands, the layout of the finger is missing | `docs/acceptance/M4-ACCEPTANCE.md` |
| **M5** … **M9** | iPadOS, remote sources, cloud, the rest | open | `docs/ROADMAP.md` |

## 2. What is running

| What | State |
|---|---|
| **The acceptance of M1** | The sixth measurement is written. Three reasons remain: the manual protocol on a real macOS machine, the benchmarks of the specification and the property test of the rename |
| **The milestone M2b** | The catalogues are in sync, the gate against hardcoded texts stands, the error messages are translated, the sizes and the dates follow the language, and the language changes while the program runs: the actions `app.language.de`, `app.language.en` and `app.language.fr` write the choice into the configuration file and the interface follows in the next frame. Open: the third language as a product promise and the text files of the stores |
| **The milestone M3** | Accepted with two open points — the manual protocol on real Windows and BSD machines, and the release signing |
| **The milestone M4** | The seam of the input is drawn. Keyboard, pointer, finger, remote control and gamepad bind to the same actions. Open: the layout of the finger, the sheet dialogs, the Android build |
| **The running program** | The program can be watched without a screen: the argument `--headless` builds the same surface as the window, draws one frame without a display server, announces itself with the line `ready` and waits for the end of the input. Four tests look at the running process — the sockets it opens, the user it runs under, the words with which it asks for something and the files it writes. |
| **The rules of the security section** | The switches of the file of the settings reach the subsystems: a rule whose switch is off is not executed at all — the copy compares no checksum, a symbolic link stays a link, the viewer reads only on demand and the listing reads the directory again before it is shown. The test of the operations proves the effect, the test of the application proves the way there. |
| **The about dialog** | The dialog names the version of the program and the five kinds of file that the program opens — text, hex, image, the content of an archive and the metadata — with the formats of every kind in parentheses. The names come from the enumerations of the viewer crate and of the archive crate, so the dialog cannot name a format that does not work. Open: the count in the running window, because the environment of the round has no display. |
| **The chain from the key to the file** | The commands of the surface became the jobs of the waiting room. The copy, the move, the deletion and the rename now reach the file system of the host. Open: the run on a machine with a screen, which the sandbox does not have |

## 3. The measured state

| What | Number |
|---|---|
| Tests | **1752 green, 0 red, 0 skipped** — measured on 21.12.2026 on the Linux machine of the developer |
| Test binaries | 105 test binaries and 15 doctest collections |
| Gates that prove themselves | **67 runs of the negative test** — every one of them turns red on a broken state and green again after the repair. Last measured on 21.12.2026 on the work of this round: **PASS**, 67 of 67 (the log stands in `docs/acceptance/logs/check-gates-negative.log`). |
| The three new tests of the running program | **three negative proofs, all red on a broken state and green again after the repair** (20.12.2026) — the program opens a socket: the test `the_start_opens_no_socket` goes red and names the socket of the process; the program prints a request for rights: the test `the_process_never_asks_for_elevation` goes red; the program writes a file into the temporary directory: the test `every_write_is_inside_the_configuration_directory` goes red and names the file |
| The linter | `cargo clippy --workspace --all-targets --locked -- -D warnings` — **no warning** |
| The formatting | `cargo fmt --all -- --check` — **without a deviation** |
| The licences | `cargo deny check` — advisories, bans, licences, sources: **ok** |
| The consistency gates | **21 in the collection** of `scripts/check-consistency.sh`, all green — and they run in **every** job of the matrix, not only in the one that checks the quality |
| The benchmarks of the project | **8 benchmarks**, every one of them with a threshold that it checks the measurement against — and two of them prove that the threshold has teeth by measuring the old algorithm in the same run |
| The pipeline | **12 of 12 jobs green** on the commit `1351fad` (20.12.2026) — Linux, macOS, Windows, FreeBSD, **NetBSD**, Android, iOS, the three cross builds, the performance and the night run. The tests of the start-up and of the memory ran in the jobs of macOS and of Windows and were green on both. The run of the commit `f4de130` before it was green as well. Before that: **12 of 12 jobs green** on the commit `e63f287` (20.12.2026) — Linux, macOS, Windows, FreeBSD, **NetBSD**, Android, iOS, the three cross builds, the performance and the night run. The four new tests of the running program ran in the jobs of Linux, of macOS and of Windows and were green on all three; the test of the writes says on Windows what it can see and what it cannot, because the known folders of the system decide the place of the configuration there. The run of the commit `6eb1b97` before it was cancelled by GitHub — the commit with the proofs of this round came after it. Before that: **12 of 12 jobs green** on the commit `fcad57b` (18.12.2026) — Linux, macOS, Windows, FreeBSD, **NetBSD**, Android, iOS, the three cross builds, the performance and the night run. The run before it ended with 11 of 12 jobs: the job of macOS was cancelled by GitHub, which had no runner for it. Before that: **12 of 12 jobs green** on the commit `84523cb` (17.12.2026) — Linux, macOS, Windows, FreeBSD, **NetBSD**, Android, iOS, the three cross builds, the performance and the night run. The performance job measured the factor of the copy at **1.000** and the defective copy that moves the volume of the file three times at **0.333**; the checksum of the core reached **2.11 GB/s** and the checksum of the archive **2.10 GB/s**, while the plain algorithms stayed at 480 MB/s and 235 MB/s — the gate of the copy and the two gates of the checksum hold on the machine of the runner. The run before it ended with 11 of 12 jobs: the night run failed on a test of the queue that raced with the worker, and the race was repaired (the finding 125). The run before that one was interrupted once: GitHub cancelled the jobs of Windows and of the night run with the reason "a higher priority waiting request for CI-refs/heads/main exists"; both jobs were run again and were green. Every job of the pipeline builds with the lock of the versions, and the lock file of the workspace was not changed by the build. The runs between the 15th and the 16th of December ended with 11 of 12 jobs and with the job of macOS cancelled — GitHub had no runner for it ("The job was not acquired by Runner of type hosted even after multiple attempts"), and not one step of the job ran; GitHub writes the reason itself: "Due to capacity constraints, jobs targeting macOS arm64 runners may experience longer queue times." |
| The language catalogues | 3 languages, 174 keys, the same set of keys |

## 4. The decisions of the owner

The four open points of the implementation are decided. They stand in the specification in section
14.2, and the code follows them.

| Question | Decision | Affects |
|---|---|---|
| The reference for the series name | The directory name is the default, it is always visible, and it can be overridden | M1, M2 |
| The scope of the action palette | Only the actions that are reachable in the current context are shown | M8 |
| The size limit for a network answer | A reading budget that the user sets in the settings; the default is 64 MiB, zero turns the limit off | M6 |
| The placeholder dialect in the rename dialog | Square brackets in the dialog, curly braces in the named templates | M1, M2 |

## 5. What this milestone found

The milestone is not green because nothing happened. The check found **real errors** — in the code
and in the tests:

**Errors in the code**

1. The list of the text keys counted 106 entries and held 107.
2. The watcher of the temporary file carried a `Debug` that the trait bearer cannot fulfil.
3. The translator carried a `Debug` that the bundle of the Fluent library cannot fulfil.
4. The enumeration of the directory entries delivered file names instead of the entries that the
   comparisons need.
5. The check plan of the rename reported the same conflict twice.
6. The check of the archives compared the checksum even when the entry had no content — a symbolic
   link was reported as damaged.
7. The empty key binding reported "unknown key" instead of "empty binding".
8. The messages of the errors stood in English texts in the source — the status line showed them to
   the user.
9. The character functions carried eight or nine parameters that were always the same.

**Errors in the tests that carried false assumptions**

10. Two tests of the directory tree expected the root of the volume not, although the code provides
    it.
11. Two tests of the rename checked a situation that is no conflict.
12. Two tests of the comparison compared a directory that did not exist.
13. A test of the checksum passed no content and expected a result all the same.
14. The integration test of the directory entries was dead code — it was never in the manifest.

**Gaps that the check uncovered**

15. The job queue had **not a single test** — the retry of the failed entries was implemented, but
    it never ran.
16. The container adapters of the archives had **not a single test** — now they have 32.
17. The detection of the format knew **no compressed TAR** — the four compressions of the adapter
    were unreachable through the public API.
18. The file `keymap_view.rs` had grown to 999 lines and was therefore above the maximum of 900. It
    is split now: the input in `keymap_view/stroke.rs`, the binding in `keymap_view.rs`.
19. The negative test used the central target directory and polluted the binaries.
20. `AGENTS.md` named 400 and 550 lines, where the specification (NFR-14) and the gate say 600 and
    900. The file says itself that the specification wins.
21. Three gate scripts had lost the executable bit on GitHub. The way that writes the content does
    not carry the mode — therefore there is `scripts/restore-executable-bits.sh` now.
22. **The rename of M1 existed only half.** The *execution* exists and is tested — atomic, with the
    detection of conflicts and with the taking back of a failed rename. The *formation* of the new
    name from a template was missing: the placeholders, the searching and the replacing, the
    counter, the determinism, the preview, the list of the conflicts, the stored templates and the
    padding with zeros.
23. The **derived random value** was written with sixteen characters instead of eight: the width of
    a format is a *minimum*, not a maximum. A 64-bit hash does not fit into eight places without
    being cut short.
24. The module `format` of the i18n crate was **never compiled** — it was not declared. The first
    build of the crate would have been red.
25. Fluent does not register its built-in functions by itself. `NUMBER($count)` was therefore an
    unknown function, and the message fell back to the key.
26. Fluent 0.16 writes a number **without** the separators of the language — the field
    `use_grouping` exists, but it is not used. The numbers of the interface carry the separators
    now, because the i18n crate formats them itself with the rules of CLDR.
27. An argument of the interface had **no name**.
28. **`cargo clippy` was broken for hours** and looked like clean code. The compiler reads its
    source with "-" from the standard input, and that carried the output of the previous command.
    The wrapper `scripts/cargo.sh` empties it and points cargo at the real driver of the toolchain.
29. **The negative test found the error of the lead instance.** After the change to `Iterator::find`
    the source was no longer formatted after `cargo fmt` — and `cargo fmt --check` did not see it,
    because the call failed on the poisoned standard input and the error came as "failed to run
    rustc". The gate test found it because it calls `cargo fmt` **in a copy** whose standard input
    is empty.
30. **The standard input of the shell carries the output of the previous command.** `rustc -` reads
    it as Rust source and dies with "unterminated character literal". That was the cause of the
    "Operation aborted" messages — **no** memory problems, but a poisoned stdin. Every cargo call
    now gets `< /dev/null`.
31. **The input knew only the keyboard.** `InputEvent` and `Binding` carried only `Key` and
    `Palette` — the table of the bindings could not name a click or a tap, although the interface
    already knew `Context::Pointer` and `Context::Touch`.
32. **There were no default bindings in the code at all.** The bindings stood only in
    `config/keymap.toml`, and that file is never written — it never comes into being on the user's
    machine, and `read_keymap()` returned `None`. The interface had not a single binding: no `F5`,
    no `Tab`. The gap showed itself while the defaults were written, because the default of the
    controller context was `Grip` — and `Grip` is no key.
33. **The swipe went out twice.** The gesture went out when the finger passed the distance and
    once more when it lifted. The test found it.
34. **The formatter and the generator contradicted each other.** The generated file was broken up
    by `cargo fmt`, and the generator compared the bytes. The comparison now reads the content —
    the bindings — and leaves the spelling alone.
35. **The check of the bindings knew three contexts only.** It saw `dpad` and `controller` and
    measured on them whether every action is bound. The contexts `pointer` and `touch` were
    unchecked — and would have stayed empty without a gate noticing.
36. The formatter of `benches/interaction.rs` had never run.
37. **The commands of the surface were never read.** The surface produced the commands — copy, move, delete, rename — and `take_commands()` had no caller in the whole tree. The engine, the waiting room and the interface existed, and nothing joined them: the application could not copy a file. The adapter that translates the commands into the jobs closes the chain.
38. **The directory was never read.** The command that asks for a directory was produced and read by nobody. The panels stayed empty, and a file manager with empty panels shows nothing at all. This was the fourth gap of the same kind, and it is the one that made the application a file manager in name only.
39. **The quick view never showed anything.** The seam `PreviewSource` existed, and the desktop build never implemented it. The viewer could read a file and the quick view could show lines — and the two never met.
40. **The security rules were never applied.** The plan of the rules was reported on the screen and never reached a job: the copy compared no checksum, and the quick view read files that the rule forbade. The rules travel with the job now.
41. **The licence check never ran.** The advisory database needs a lock file, and the home of the sandbox lies on an NFS mount that cannot hold one. The check failed with the message of the lock, and nobody read it as a failure of the check. A withdrawn version of a crate was therefore in the tree. The script `scripts/audit.sh` puts the database on a local disk, and the withdrawn version was replaced.
42. **The number of the tests was too high in the reports.** The count was taken over the output of the test run with `strings`, which joins lines that the program wrote into one buffer without a line break — and the count then added up every number of a line, the zeros behind *failed*, *ignored* and *measured* with it. The figure was four times the number of the test binaries too high, and it looked plausible enough to be believed. The script `scripts/count-tests.sh` counts the tests now, and the figure in this document is 1448 and not 2004.
43. **A key that does nothing said nothing.** The surface reports the actions that belong to a later milestone — the drive list, the action palette, the search in the viewer — and the command that carries the report was never read. The user pressed a key, the program did nothing, and **nothing said so**. A key that does nothing without a word looks like a broken key. The status line carries the notice now, and it names the action. The gate `scripts/check-commands.py` proves that no command of the surface leads nowhere.
44. **Two getters carried a `get` where the project writes `lookup_with`.** In Rust a getter carries no `get`, and the rule of NFR-17b is that a name says what a thing is. The check of the names found them: `Texts::get_with` and `Texts::get_by_key`.
45. **The hex dump was calculated and never shown.** The desktop adapter builds the dump of a file that is no text, the lines are handed to the viewer — and the viewer replaced them with a notice: "this file is no text file". The bytes the user asked for were computed, carried across the interface, and then dropped at the last moment. The dump stands in the area now, the notice stands above it.
46. **The surface was never drawn in a test.** Every test of the interface proved the *state* of the shell; none of them drew it. A file that the shell carries and never draws is a file the user does not see. Three tests draw the surface now: the viewer with a text, the viewer without a file, and the viewer with the bytes of a file that is no text.
47. **The primary key of the platform was never set.** The actions are the same everywhere, only the key differs: `Cmd` on macOS and on iPadOS, `Ctrl` everywhere else. The shell always listened for the control key — on a mac every shortcut with a modifier was dead, and the key looked broken. M1 is the milestone of macOS. The composition root decides now, and the test drives both keys.
48. **The viewer could not be closed.** The viewer opens in an area below the panels, and the area takes the room of the panels. The function `close_viewer` existed and nobody called it, and no action existed at all. The action `viewer.close` is in the catalogue now, in all five contexts.
49. **The theme of the project was never shown.** The colours are built in one place — and that place was never called. The window showed the standard colours of the framework, and the theme of the project existed only in the source.
50. **The priority of a job did not change the list.** The queue runs the job with the highest priority first, and the list of the jobs showed the order in which they were submitted. The list shows now the order of the execution — what is going to happen next.
51. **The notice of an action that cannot do anything was built twice.** The shell built it in the language of the interface, the adapter built it again in English. The shell is the only place that knows the language, and it is the only place that builds the notice.
52. **Five getters and setters were never used.** `is_case_insensitive`, `other_mut`, `rename_dialog_mut`, `toggle_overlay`, `set_active_side`, `set_arrangement` — doors into rooms that nobody entered. Two of them now carry the path that sets the state, the others are gone. The gate `scripts/check-dead-code.py` asks for every public function of the workspace: who calls it?
53. **Six settings of the configuration were read and never applied.** The user writes in the file whether the hidden files and the files of the system shall be shown, how many workers the waiting room shall have, what the right mouse button does, how a directory is synchronised, and whether the session comes back. All six were read — and nothing happened. The user writes the value, sees nothing change, and concludes that the program is broken.
54. **The composition could not be tested.** The functions that build the application out of the configuration lived in the binary, and a composition that lives in the binary drifts apart from the configuration without anyone noticing. The composition is a module of the library now, and the settings of the user are proven to reach the shell.
55. **Eleven functions of the workspace are called by nobody.** A library has functions that its own workspace does not use — that is what a library is for. But eleven public functions were called nowhere, and three of them are the seams of the tests. The gate `scripts/check-dead-code.py` asks every function: who calls it? The eleven are named in the gate with the reason why they stay, so that a new one is noticed.
56. **The gate of the commands was blind in one eye.** The gate read the enumeration of the commands until the first brace after the opening one — and a command that carries a field ends with a brace. It saw twelve of the fifteen commands. The three it did not see were never carried out: the exchange of the two panels, the menu and the command that leaves the application. F10 did not close the program. The gate sees all fifteen now, and it knows both places that carry commands out — the adapter of the file system and the frame of the window.
57. **The exchange of the two panels did nothing.** The command was produced and nobody carried it out — the user pressed Ctrl+U and the two panels stayed where they were. The adapter exchanges them now, and a test proves it.
58. **The program could not be closed with the keyboard.** The command that leaves the application was produced and never carried out. The frame closes the window now, and the program ends with it. On macOS this is the difference between an application that can be left and one that cannot.
59. **The menu of the application says that it comes later.** The menu is a native menu of the system, and it belongs to the milestone of the platform integration (FR-28). The action says so in the status line instead of pretending that a menu opened.
60. **The synchronisation was unreachable.** The comparison of two directories, the plan of the synchronisation and the job that carries it out — all of it existed, and no key reached it. The setting `sync_mode` of the configuration file said which way the synchronisation goes, and the setting was read and never applied. The action `panel.sync` is in the catalogue now, in all five contexts, the adapter builds the plan and starts the job, and the way of the user reaches the job.
61. **The advisories are all gone.** The check of the licences reported an unsound defect in `rustix` — the functions of the extended attributes marked bytes as written that the system call never wrote. That is undefined behaviour that safe code can reach. The update to `rustix` 1.1.6 fixed it, and it took the four unmaintained crates with it. The check says: advisories ok, bans ok, licences ok, sources ok.
62. **Six tests shared one name in the temporary directory.** Two runs of the tests worked on the same file, and one of them removed what the other one needed. The test of the archive that is taken out of the container was flaky because of it, and it failed once in thirty runs. The names carry the number of the process now.
63. **The undo existed and no key reached it.** The ledger of the undo was a library, the notice of the undo area was drawn — and the state that says "there is something to take back" was never set. The user copied a file and could not take it back. The action `panel.undo` is in the catalogue now, the adapter records what it copies, and the undo removes the copies — the notice names the limitation, because the undo of the product is partial (FR-26).
64. **The right mouse button had no binding at all.** The setting `right_click_action` was read and never used, and the button itself was bound to nothing: the user pressed it and nothing happened. The action `panel.right_click` is in the catalogue, the setting reaches the shell, and the button either marks the file under the pointer or says that the menu of the system comes with the milestone of the platform integration (FR-17, FR-28).
65. **The plan of the synchronisation was shown nowhere.** The document of the plan was built and then thrown away: the user started the synchronisation and saw nothing that told him what it was going to do. The plan stands in the area of the viewer now, in the mode `sync-preview`, and the user reads it before he lets anything happen (FR-22b).
66. **The state of the session was never written and never read.** The setting `restore_session` was read and never used, and the program always opened in the working directory — the user walked to the same place again and again. The two directories of the last time are the ones that the panels show now. The rule of the security section decides whether the state is written at all: the profile `safe` leaves nothing behind (FR-16).
67. **The key of the menu said that the menu comes later.** The interface draws a menu bar in the top of the window, and it carries every action of the catalogue — the menu was there all the time. The action says now where it stands, so that the user who looks for it with the keyboard finds it.
68. **The drawing promised a thing that it did not do.** The comment in the drawing said: "on a touch screen the panels are always stacked" — and the drawing took the arrangement of the user, whatever the context was. The panels stood next to each other on a tablet, and the finger had to reach a target of twenty points. The decision stands in a function now, and the function is tested.
69. **The buttons of the menu bar and of the toolbar were not targets of a finger.** The rows of the list grew to forty-four points in the touch context, the fields and the buttons of the dialog as well — the buttons of the two bars did not. They used the measures of the platform and not those of the context, and on a Windows tablet that meant twenty points. The bars ask the profile now, and the profile knows the context (FR-106).
70. **The Android application was a name on a list.** The crate existed since M0 and said what it would become — but there was no project, no manifest, no shell and no bridge. The rules of the documents now stand in the Rust core (the order of the list, the operations that a document allows, the reason for a refusal), the C interface that the shell calls stands beside them, and the Gradle project, the manifest and the Kotlin shell stand in the repository. The build of the library needs the NDK of the machine that builds — the sandbox has none — but the code is here and it is tested.
71. **The bridge of the mobile systems was written twice.** The rules of the documents and the C interface were written in the crate of Android — and the shell of iPadOS would have needed a copy of them, and a copy drifts apart. The bridge is a crate of its own now, and the two shells load the same one. The rule of the boundaries of the crates learned the case: an application may share the bridge, and the bridge may stand on the crates of the product.
72. **The iPadOS shell was a name on a list.** The Swift package, the shell with the split view, the bookmarks of the released directories and the handling of a revoked permission stand in the repository now. The permission is the decision of the user, and the application asks before it reads — and it says that the permission is gone instead of failing silently.
73. **The pipeline of the project was broken and said nothing.** Every run of the CI ended after zero seconds with the hint that the workflow file has a problem — and no gate was shown, because the file never reached a gate. Two defects sat in it: a `with:` section under a step without a `uses:`, and a `schedule:` inside a job instead of next to the trigger. GitHub rejects the whole file over the second one, so the macOS job and the cross builds of the BSDs never ran — and the macOS build of the archive, which does not compile, was not noticed for a week. The gate `scripts/check-workflow.py` knows the three rules that GitHub holds a file to, and it is in the collection of the consistency gates.
74. **The archive of the product built on Linux and nowhere else.** The mode of an entry was held in a number of thirty-two bits, but the width of the mode of the system is the width of the system: thirty-two bits on Linux, sixteen on macOS and on the BSDs. The crate was therefore built for one system, while macOS is the first system of the product. The bits follow the system now, and a test proves that the width of the mode is the width of the system — the test runs on every system that builds the crate, and the macOS job of the CI proves the rest.
75. **A file manager in Rust was found, and it is AGPL.** Arke renders with the GPU on Windows and is faster than the File Explorer of Windows by a factor of two hundred — and it stands under the GNU AGPL v3, while the product stands under MIT or Apache-2.0. Its own README says that the parts that make it fast are specific to Windows — the index of the master file table and the integration of the shell — and that the core is mostly independent of the platform. The interface of Arke is built with another framework than the product uses, so ninety percent of its lines are of no use here. What is free to take is the method of the measurement: the scenarios of twenty thousand files into the bin, of a folder with a hundred thousand files and of a hundred and twenty-eight megabytes of memory are ours to measure, and the numbers of another program are ours to compare with.
76. **The project stands under a different licence from today.** The promise of `MIT OR Apache-2.0` — take it, change it, sell it, and nobody may force you to publish the change — is gone. The owner found a file manager in Rust that is two hundred times faster than the file explorer of Windows, and it stands under the AGPL; taking from it and keeping the old promise cannot both be true. The project stands under `AGPL-3.0-or-later` now, with the additional permission of section 7 for the Apple App Store — the way Signal and Nextcloud iOS do it. The permission grants more and takes nothing away: the project stays under the AGPL, the source code stays available, and the application in the store stays free for the user. The decision stands in ADR-0007, the gate `scripts/check-licence.py` watches it, and the thanks to Koimsurai stand in the readme.
77. **The scenarios of Arke are now our own performance goals.** Opening a directory with a hundred thousand files in less than a second, and deleting twenty thousand files in less than two — our numbers are ours, and the numbers of the other program are the value to beat. The benchmark stands in `benches/bulk_operations.rs` and it fails when the time is too big; a benchmark that only prints a number holds no gate.
78. **The pipeline was broken, and it was hiding four defects.** The file of the workflow was rejected by GitHub, so no job ever started — and the macOS build of the archive, the build of Windows and two tests were never run. In the first hour after the repair the pipeline showed: the archive could not compile on Windows because the import of the descriptor stood without its guard; a test wrote into "/photos" at the root of the file system and passed here and failed on the machine of the CI; two tests failed on macOS because the temporary directory there is a link into "/private/var" and the comparison walked over one name and not the other; and the job of the performance broke on its own arguments, because it passed the arguments of the framework to the unit tests of the crates.
79. **A test of the security wrote into a real system file.** The test that proves that the attack of the path traversal is real built an archive with the name "/etc/passwd" and wrote it with the unhardened extraction. As the user "root" — and the sandbox of the project runs as root — the test overwrote the password file of the system, and as an ordinary user the test failed, because the write was refused. The attack of the test now carries the absolute path of a file inside the temporary directory of the test: the attack is the same, the damage stays in the place where a test may cause it. The test also proves now that nothing left the temporary directory.
80. **The archive of the product did not compile on Windows.** The crate of the archive holds the extraction, and the extraction on a Unix system hangs every access on a descriptor of the destination directory — a thing that Windows does not have. The descriptor and the file of the write stood without their guard, and the crate did not compile for Windows at all: the job of Windows never ran, because the file of the workflow was rejected. The descriptor and the file of the write stand behind their guard now, and Windows opens the file over the path, creates the directories over the path and refuses a symbolic link there as well.
81. **The job of the performance gave its arguments to the wrong programs.** The command "cargo bench --benches" takes the library of a crate with it — the library is a benchmark target of its own — and the test harness of the library does not know the option "--output-format" and refuses it. The four benchmarks of the project are named one by one now, and the arguments of the framework reach the four and nothing else.
82. **The night run had no fuzzer.** The command "cargo fuzz" is a command of its own and not a part of cargo, and it was missing on the fresh machine of the night. The night run failed after half a minute with "no such command: `fuzz`". The tool is installed in the night run now, and the target of the fuzzer stands in the repository as it stood.
83. **The mobile targets built the desktop program.** The cross build of the whole workspace for a phone brought the window framework of the desktop with it, and the backend of the Wayland does not compile for a phone: the cross build of iOS died in it, and the cross build of Android died in the activity of the Android. Every target gets the crate that belongs to it now, and the mobile crates are checked and not linked — the link step of a shared library needs the SDK of Apple and the NDK of Google, and both come with the milestones M4 and M5. The two lines of the matrix are green and say exactly what they prove: the code of the project compiles for the target.
84. **Two rows of the table of the acceptance were broken, and the gate stepped over them.** The criterion AC-M2-47 stood three times in the table — twice of them with five columns instead of six, without the column of the pass condition. The gate that checks the table reads only the rows with six columns, so it never saw the two broken rows, and it reported that the identifiers are unique. A gate that cannot read a row cannot judge it either, and a gate that says "unique" while the identifier stands three times in the file is worse than no gate. The gate reports such a row now, the two broken rows are gone, and the evidence of the two criteria of the performance carries the measured numbers of this machine: 74.5 ms for the listing of a hundred thousand files and 355.8 ms for the deletion of twenty thousand files.
85. **The project was renamed.** The owner renamed the project to **PhairCommander**, and the name stands in the names of the crates, in the names of the directories, in the names of the files, in the module names, in the code, in the documentation, in the pipeline, in the images, in the identifiers of the stores and in the repository on GitHub. The name is replaced everywhere at once: the crates are `phaircommander-*`, the packages of Kotlin and of Swift carry the new name, and the repository on GitHub is `mazer666/phaircommander` — the old address answers with a redirect, so every link that exists keeps working. Two places keep the old name on purpose: the archive of the handovers of 2026 and the logs of the acceptance. Both are the record of what happened on a day, and a record is not rewritten.
86. **The longer name made two files too long.** The names of the crates carry two letters more than before, and the formatter wraps the lines that grew too wide. Two files crossed the hard limit of nine hundred lines — the shell of the interface with nine hundred and one lines and the extraction of the archive with nine hundred and twenty-one. The pipeline found it first: the check of the formatting is one of the first steps of every job, and it was red in four of the jobs before a single line of code was built. The shell is now the state and the drawing, and the dispatch of the actions lives in a module of its own; the extraction is the engine, and the place where a file may be written and the writing of the entries live in a module each. All three files of each pair are far below the limit.
87. **Three more defects came out of the jobs of the pipeline.** The build for Windows failed on an import that only the way of Windows uses and that nothing uses there. The manifest of the fuzzing carried the key "cargo-fuzz" twice — once as a flag and once as a table — and the manifest was therefore not readable at all: the night run died before it began to fuzz. And the check of the version of the two tools read the third field of a line whose form is not the same in the two tools, so the field was empty and the check was red on a version that was installed correctly. The three are repaired: the import is gone, the manifest carries the flag alone, and the version is read out of the output as a number.
88. **The manifest of the fuzzing inherited from a workspace that does not hold it.** The package of the fuzzing is excluded from the workspace on purpose — it needs the nightly compiler and the sanitizer — and a package outside the workspace cannot inherit the values of the workspace. The manifest asked for the edition of the workspace and found none, and the night run died before it began to fuzz. The package writes its values itself now. The build for Windows found two things more: a test that creates a symbolic link on the disk, which Windows allows only with a privilege that a machine of the pipeline does not have, and a crate of Android that declared the bridge without using it — the shell of Android loads the same bridge as the shell of iPadOS, and the crate says so now.
89. **The check of the licences said no to the licence of the project itself.** The allow list of cargo-deny holds no copyleft on purpose — the rule is about the code that is used, not about the code that is written. But the crates of the project were not marked as private, so the tool read them as crates that would be published and rejected their AGPL. Every crate of the workspace carries `publish = false` now: they belong to the application and nobody publishes them. The check of the advisories found four holes in two libraries of the tree — three in the JSON library and one in the library of the addresses — and four crates that had been withdrawn; the versions of the tree are updated and the check is green. The negative proof of the gate of the dead code pointed at a file that the dispatch has left, and it points at the file of the dispatch now.
90. **A container stored the name of an entry with the separator of the system.** The path of the system uses the backslash on Windows, and the writer of the containers took the path of the name and put it into the container as it was. A ZIP written on Windows therefore carried the name "docs\\readme.md", and a program on another system read it as one file with a strange name — nine tests of the adapters failed on the machine of the pipeline. A container stores the name of an entry with the slash of the format, and the writer writes the slash of the format on every system now. The helper that does it is `format_entry_name`, and a test reads the name out of the container and proves that it carries the slash.
91. **A test compared a path with a string.** The path of the resolved name carries the separator of the system, and the test compared the path with the name as a string — the string of Linux and the string of Windows. Two paths are equal when their parts are equal, and the test compares the paths now. The rule of the project says the same everywhere: a path is compared as a path.
92. **The list of the files that the application wrote carried the separator of the system.** The test of the profiles of the security collects the names of the files that the application wrote and compared them with the names as they are written in the project — and the collector took the name from the path, so the name carried the backslash of Windows. The list holds names and not paths, and a name is written with the slash on every system now.
93. **Six more places compared a path with a string.** The machine of Windows found them one after the other, and every one of them was the same mistake: the path of the system carries the backslash, and the test compared the path with a name written with the slash. Two paths are equal when their parts are equal, and every one of the six places compares the paths now — two of them in the tests of the operations, four of them in the examples of the documentation, and the last one in the test of the filter.

94. **The job on Windows ran the gates of the project in the wrong shell.** The standard shell of GitHub is bash on Linux and on macOS, but PowerShell on Windows — and PowerShell knows the variables of the environment not as variables ("$CARGO_DENY_VERSION" is empty in it) and does not run the shell scripts of the project at all. The job on Windows therefore ended with the message that no version was given to the flag "--version" of cargo — and the gates before it, the consistency gates, the crate boundaries and the file sizes, had run in a shell that does not exist on the machine: the job reported the success of gates that never ran. Three things were done. Every job names its shell now ("defaults.run.shell"), so that the same command means the same thing on every system of the matrix. The rule belongs to the gate of the pipeline ("scripts/check-workflow.py"), which knows four rules now — the fourth one is the shell of the job. And the rule has teeth: the negative test of the gates removes the shell from a job and shows the gate going red.

95. **The modules of the project did not all carry their head.** NFR-17a asks every module to name in its head what it owns (WHAT:), why it exists (WHY:) and where its boundary lies (BOUNDARY: or EXAMPLE:) — and the script that measures it did not exist. The criterion of the acceptance read accordingly: "NOT RUN — the script that measures the module headers does not exist yet". It exists now. `scripts/check-module-headers.py` reads all 262 module files of the workspace — the Rust modules and the scripts — and it found 18 files that named only what they were about: fifteen test modules, the shared helpers of the tests of the interface, the target of the fuzzer, the generated file of the bindings, the script of the environment of the QA runs and two more. All of them carry the three parts now, and the gate stands in the collection of the consistency gates — it therefore runs in every job of the matrix and not only in the one that checks the quality. Two things came with it: the generator of the bindings writes the example with the file and formats the file afterwards, because a generated file that the formatter would change is a deviation of the formatting in the next build of the pipeline; and the generated file carries the line of the licence again, because the generator had left it out.

96. **The architecture document described a workspace that no longer existed.** NFR-17c asks that every crate of the workspace appears in a diagram of `docs/ARCHITECTURE.md` and that every relation of the manifests appears in a diagram — and the script that compares the two did not exist. The criterion of the acceptance read accordingly: "NOT RUN — the script that compares the document with the manifests does not exist yet". It exists now: `scripts/check-architecture-diagram.py` reads the sixteen packages of the workspace and the document, and it holds the document to three rules — every package is named, every name of the form "phaircommander-..." in the document is a package of the workspace, and every relation between two packages stands in the row of the crate that uses the other one. The document needed work: the mobile bridge and the package of the integration tests stood in no diagram, and the module table named no relation at all. The table carries a column "May use" now, and it names the eight crates of the desktop application, the core under the platform, the core under the bridge and the six crates under the tests. A gate that compares the document with the manifests is a gate that catches a rename: the diagrams carried the old name of the project for a week, and nobody noticed.


97. **The benchmarks of the project held no gate.** Six benchmarks measured the target values of the performance section — and each of them compared its measurement with its threshold in an `assert!`, so a value that is too bad ends the benchmark with a failure. Nothing proved that. The rule "a benchmark that only prints a number holds no gate" was a rule in the head of a maintainer, and a rule that nobody can check is a wish. The script `scripts/check-benchmark-thresholds.py` reads every benchmark that a manifest names as one, and it holds it to two things: the benchmark names a threshold — a constant whose name says that it is a limit — and it checks the measurement against that threshold in an `assert!`. The script found two benchmarks whose thresholds were named `LONGEST_LISTING` and `ALLOWED_MULTIPLE` — they held a gate, but the name of the limit was not the name the rule asks for, and a reader who searches for the threshold of a benchmark would not find it. The gate stands in the collection of the consistency gates, and it has a negative case: the check of the benchmark against its threshold is removed, and the gate goes red.

98. **A crate of the tree was withdrawn, and nobody noticed for a week.** The check of the advisories found `owned_ttf_parser 0.25.1` — a crate three levels below the surface of the product (`eframe` → `winit` → `sctk-adwaita` → `ab_glyph` → `owned_ttf_parser`) — with the mark *yanked*. The version was withdrawn by its author, and the tree kept it. `ab_glyph 0.2.33` and `owned_ttf_parser 0.25.3` replaced it. The lesson is the one of the night run: a dependency that is withdrawn upstream is a defect that only the check of the advisories sees, and the check has to run — with the advisory database on a local disk, or it fails for a reason of the machine and says nothing about the tree.

99. **The checksum of the product was five times slower than it had to be.** The checksum of the core crate computed the CRC-32 with one table lookup and one shift per byte, and it reached **390 MB/s**. The verified copy is the default mode of the product, and it computes the checksum of the source while it copies and the checksum of the target after it — two checksums over the whole volume, at a speed that was slower than the medium carrying the copy. The checksum now consumes sixteen bytes at a time with sixteen tables of the polynomial, and it reaches **2 100 MB/s** — five times as much, with the *same* checksum: the value of the test vector `123456789` is still `0xCBF43926`, and a new test compares the fast path with the plain algorithm over every length from 0 to 4096 bytes of data that no repetition can satisfy. The implementation got it wrong the first time — the tables of the groups were in the wrong order — and the new test is what found it. The benchmark `benches/checksum_throughput.rs` holds a gate: the checksum has to reach at least 1 000 MB/s, and the plain algorithm of 390 MB/s would not have reached it.

100. **The copy of the product read every source twice.** The plain copy of the file system of the host machine called the copy of the system and then computed the checksum of the source in a second pass over the file — the bytes of the source went through the machine twice, and the copy reached 45 % of the bandwidth of the medium. The benchmark that found the defect did not exist: the criterion of the acceptance read "NOT RUN — the benchmark of the sequential copy does not exist yet". It exists now (`apps/phaircommander-desktop/benches/sequential_copy.rs`), and it holds a gate: it fails when the factor falls below 0.80. The first version of the benchmark compared the copy of the product with a *second copy* on a *second* target file. On a shared machine that measured the machine and not the copy: the writeback of one file slowed the next write down, and the two paths paid for each other. The benchmark writes both paths to the **same** target file now, alternates the order of the rounds and compares the **factor of the middle round** — the criterion of the acceptance names `dd` as the reference, and the raw block copy of the standard library is what `dd` does. The measured factor is 0.995 and 0.998 in two runs on the machine of the developer, and 1.166 on the machine of the pipeline. The interface of the file system separates the two cases now: `copy_file` copies without a checksum, `copy_file_checked` computes the checksum over the blocks that go to the target, and the source is read only once. The criterion of the acceptance AC-M2-31 is green.

101. **The container for NetBSD could not link a program, and the reason was a dangling symlink.** The build for NetBSD had been red for a week with the message "cannot find -lexecinfo". The library was in the sysroot of the container - but only its linker symlink: `libexecinfo.so` points at `libexecinfo.so.0.0`, and that file was not copied into the image. The Rust standard library of NetBSD uses the functions of "libexecinfo" for the backtrace, and the shared object that the C library of "sevenz-rust2" builds is linked against it - so the build died there, in the first shared object of the tree. The image of the cross build is written by the project `cross`, and its script copies the symlink without the file it points to. The script `scripts/prepare-netbsd-sysroot.sh` now takes the library from the base set of NetBSD - the official distribution, the same one the image was built from - and the build links against it. The program that the job produces needs the libraries of NetBSD and not the one of the backtrace: the list of the needed libraries carries `libc.so.12`, `libm.so.0`, `librt.so.1`, `libpthread.so.1` and `libgcc_s.so.1`.

102. **The checksum of the archive was eleven times slower than the checksum of the copy.** The archive crate carries its own CRC-32 — a crate below `crates/` may not depend on a sibling crate (the rule of the workspace), and the checksum of an archive must not depend on a crate that is not there. That implementation was the bitwise one: eight shifts per byte, and **184 MB/s**. It sits in the hot path of the integrity check of FR-71: the check reads every entry of an archive and computes its checksum, so the checksum was the whole of the work of the check besides the reading. The implementation now consumes sixteen bytes at a time with sixteen tables of the polynomial, and it reaches **2 108 MB/s** — eleven times as much, with the *same* checksum: the value of the test vector `123456789` is still `0xCBF43926`, and a new test compares the fast path with the plain algorithm over every length from 0 to 4096 bytes of data that no repetition can satisfy. The benchmark `crates/phaircommander-archive/benches/checksum_throughput.rs` holds a gate: the checksum has to reach at least 500 MB/s, and the plain algorithm of 184 MB/s would not have reached it. The benchmark proves that its threshold has teeth as well — it measures the plain algorithm in the same run and asserts that the plain algorithm stays *below* the threshold. The same proof was added to the benchmark of the checksum of the core.

103. **Three criteria of the rename blamed a crate that has been implemented for a long time.** AC-M1-19 (FR-30), AC-M1-20 (FR-31) and AC-M1-21 (FR-32) read "NOT RUN — the rename engine arrives in M1; `crates/phaircommander-ops` contains no implementation yet" — and the rename engine is in the crate: the placeholders with their seventeen values, the counter with its start value, its step and its width, the search with its switch for the regular expression. The three tests that the criteria name — `rename_placeholders`, `rename_counter` and `rename_search_and_replace` — exist as well, and they are green. The document said "NOT RUN" for a test that runs, and the reason it gave was wrong besides: the crate had the implementation for a long time. The criteria stand on the measured result now: the placeholder of every case, the counter that writes "001", "002" and "003", the pattern `^a(\d+)$` that replaces the name part and keeps the number, and the pattern that the engine cannot read and that changes no name. The lesson is the one of the whole document: a reason of "NOT RUN" has to name what is missing, and here nothing was missing. The command of the criterion is the one that runs the test — the criterion names the test of the crate, and the test of the crate exists.

104. **The criterion of the integrity check named a test that did not exist.** AC-M2-16 (FR-71) read "NOT RUN — the archive adapters arrive in M1; `crates/phaircommander-archive` holds only the hardened path resolution today" — and that was no longer true: the adapters, the extraction and the integrity check are in the crate. The reason of the "NOT RUN" was a test that was never written, and the criterion named it: `cargo test -p phaircommander-archive --test archive_integrity`. The test exists now. It writes an archive, checks it, damages one entry and checks it again: the intact archive reports no failed entry and one verified entry, and the damaged one reports exactly one failed entry and names it. The archive of the test is written with the method "stored" — without a compression — so that the damage falls into the content of the entry and not into a compressed stream; the container crate is therefore a dependency of the test. The criterion stands on the result of the test now.
105. **The gate of the copy measured the machine and not the copy.** The benchmark of the sequential copy computed the factor of every single round and took the median of the nine factors. But the rounds alternate their order — the raw copy pays for the writeback of its neighbour in every second round, and the copy of the product pays for it in the other rounds — so the median sat on the seam between two distributions and flipped with every change of the number of the rounds. The probe of the round showed the factors of the single rounds between 0.892 and 1.165, and the pipeline measured 0.789 in one run and 1.008 in the next: the same code, the same threshold, one red and one green. The factor is the quotient of the median of the durations of the one path and the median of the durations of the other path now, and each of the two medians stands in the middle of its own distribution. Twelve rounds, and the order of the rounds alternates, so that neither path always pays for the writeback of its neighbour. The measured factor is 0.956, and three further runs measured 0.997, 1.008 and 0.975 — the spread is five per cent instead of thirteen, and the threshold of 0.80 has twenty per cent of reserve. The benchmark measures a third path as well: a copy that moves the volume of the file three times over the medium — the defect of the finding 100 — and it stands at 0.33. The threshold has teeth, and it is proven in the same run.
106. **Four criteria of the copy blamed a crate that has been implemented for a long time.** AC-M1-07 (FR-22), AC-M1-08 (FR-22a), AC-M1-10 (FR-22c) and AC-M2-06 (FR-22d) read "NOT RUN — the copy modes arrive in M1; `crates/phaircommander-ops` contains no implementation yet" — and the crate carries the copy modes, the four policies of a conflict, the verification of the target and the atomic copy since a long time. The reason of the "NOT RUN" was a test that was never written: the criteria name an integration test of the crate, and the tests of the crate live as unit tests inside it. The four integration tests exist now — `conflict_policies`, `copy_modes`, `verified_copy_detects_corruption` and `atomic_copy` — and the criteria stand on their result. Two things came with them. The copy of a tree and the copy of one file are two different things: `execute_copy` walks a tree, and the first version of the test of the policies copied a single file and therefore copied nothing — the two negative cases of the test, "ask" and "never", were green because no file had been copied at all. The test counts the copied and the skipped files now, so that a case that does nothing cannot look like a case that behaves. And the atomic mode was proved the other way round as well: a comparison that fails leaves the target untouched and removes the temporary file again.
107. **Two criteria of the synchronisation blamed a crate that has been implemented for a long time.** AC-M2-07 (FR-22e) and AC-M2-08 (FR-22f) read "NOT RUN — the synchronisation arrives in M1 and M2; `crates/phaircommander-ops` contains no implementation yet" — and the synchronisation is in the crate: the plan with the state of every file, the fingerprint of the plan and the approval of the user. The two integration tests exist now — `sync_mirror_plan_lists_the_deletion` and `synchronisation_produces_a_plan` — and the criteria stand on their result. The plan of the mode "sync-mirror" names the deletion of the file that exists only in the destination, and the file is still there while the plan is shown: the plan moves nothing, and the file is gone only after the user confirmed the plan. The plans of the other five modes hold no deletion entry — the mode "sync-mirror" is the only one that deletes.
108. **Two criteria of the viewer blamed a crate that has been implemented for a long time.** AC-M1-31 (FR-51) and AC-M1-32 (FR-52) read "NOT RUN — the viewer arrives in M1; `crates/phaircommander-viewer` contains no implementation yet" — and the viewer is in the crate: the recognition of the character set with the byte order mark of UTF-8, UTF-16 in the little-endian order and UTF-16 in the big-endian order, and the hex dump with its three columns. The two integration tests exist now — `text_encoding_detection` and `hex_dump` — and the criteria stand on their result. The recognition errs on the side of the text: a file that carries null bytes in every second place is read as UTF-16 even when it is no text, and the test proves that rule as well. The dump of the sequence 0x00 0x01 0x41 0x42 0xff shows the offset, the bytes and the printable characters, and the letters "A" and "B" and a point for every other byte.
109. **Four criteria of the archive blamed a crate that has been implemented for a long time.** AC-M1-37 (FR-65), AC-M1-38 (FR-66), AC-M1-39 (FR-67) and AC-M1-40 (FR-68) read "NOT RUN — the archive adapters arrive in M1; `crates/phaircommander-archive` holds only the hardened path resolution today" — and the crate holds the adapters, the extraction and the integrity check since a long time. The two integration tests exist now — `archive_is_a_virtual_directory` and `archive_formats` — and the criteria stand on their result: every format of the specification, ZIP, TAR, TAR.GZ, TAR.BZ2, TAR.XZ, TAR.ZST and 7z, is written, read again and the content of the entry compared with the content that was written; and the archive lists its entries without changing a single byte of the file on the disk. Two criteria of the four stay open, and they say why now: the entries of an archive have to be listed in the panel of the user and copied into the other panel — that is the application, and the application opens no window in this environment; and the encrypted containers of FR-68 are not implemented at all. The reason of the "NOT RUN" was wrong in every case, and a reason has to name what is missing.
110. **The conflict policy of a job was lost when the job started.** The queue accepted a
change of the policy of a queued job and wrote it into the history of the job — and
nothing else. The field that the execution reads did not exist, so the copy of the job
ran with the policy of the moment the job was created. A user who changed the policy of
a job to "always overwrite" saw a job that skipped the file instead. The job carries
the policy now, the snapshot shows it, and the execution works with it. The test
`queued_job_is_editable` proves it: the job that was changed writes into the new
destination and overwrites the file that was there, instead of leaving it alone.

111. **The rate of a job never reached the interface.** The progress of a job has known
the bytes per second and the estimate of the rest since FR-22g and FR-24 — the fields
were in the structure of the progress. The sink of the queue did not write them into the
snapshot: the interface read the bytes that were done and no rate. A user who waited for
a copy of ten gigabytes saw a progress that never said how long the rest would take.
The sink writes both values now, and the test
`job_reports_progress_and_can_be_cancelled` proves that the rate is missing while the
job has not run a second and that it appears with the estimate afterwards.

112. **The file system of the memory could not tell a file that was written again from
one that was not touched.** Every file of the fake file system carried the same time
stamp, so a test could not prove that the retry of a job touched the failed files and
nothing else — the criterion AC-M2-09 asks for exactly that proof, with the time stamps
of the seven files that succeeded. Every copy of the fake file system now carries a time
stamp of its own, and the files that the fake writes keep the time stamp they had. The
test `failed_items_are_retried_on_their_own` proves that the seven files keep their
time stamp through the retry and that the three failed files are in the target
afterwards.

113. **The queue of the jobs could not hold a job without a worker.** A queue started at
least one worker, and the worker took the job that was submitted in the same instant.
A test that wanted to change a queued job therefore raced a worker that took it away.
A queue may be built without a worker now: it takes the jobs and leaves them in the
state queued. That is the buffer of the composition root before it starts its workers,
and it is the way the tests of the queue hold a job in the state queued.

114. **Sixteen criteria stood on "NOT RUN" with a reason that was no longer true.**
Twelve of them name a test that exists and is green: the five tests of the queue that
were written for this round — `queued_job_is_editable`,
`running_job_can_be_paused_and_cancelled`,
`job_reports_progress_and_can_be_cancelled`, `a_job_collects_its_errors` and
`failed_items_are_retried_on_their_own` — and seven that existed already and were never
counted: `rename_conflict_jump`, `series_detects_season_and_episode`,
`series_name_defaults_to_the_parent`, `series_zero_padding`,
`rename_reports_forbidden_characters`, `the_filter_matches_without_a_dialog`,
`the_filter_pattern_language`, `the_filter_can_be_limited_to_a_kind`,
`the_filter_searches_deeper` and `the_filter_survives_a_directory_change`. Four of the
sixteen stand on a measured half, because their manual part needs a machine with a
display. The reasons of the other forty-four criteria of the "NOT RUN" block said that
the implementation arrives in M1 and that the crate holds no implementation yet — and
both were wrong. Every one of them names now what is missing: the test that was never
written, the section of the configuration that does not exist, or the machine with the
screen.

115. **The pipeline built without the lock of the versions.** The lock file of the
workspace is committed, but no call of the pipeline passed the flag --locked, so a
dependency could have been resolved anew in a job without anyone noticing. Every build,
every test run and every measurement of the pipeline carries the flag now, and the
criterion AC-M0-13 (NFR-21) can stand on the run of the pipeline. The run 49668648410 on the
commit 188cbe7 was green in all twelve jobs, and the lock file of the workspace was not changed
by the build.

116. **The wording of AC-M0-10 contradicts the decision about MPL.** The criterion
expects the licence check to refuse MPL; the configuration of `deny.toml` allows
MPL-2.0 on purpose, because MPL is a weak copyleft that obliges only the files of the
dependency itself. The check of the licences runs in the pipeline and is green (the run
49668648410 on the commit 188cbe7), and the dependency tree carries no copyleft — but the
wording of the criterion has to be brought into line with the decision before it can stand on
a result.

117. **A move with a selection moved nothing.** The executor removed the source of a move only
when the job carried no restriction — and every job of the application carries one, because the
user selects the entries and the job is limited to the selection. Every move of the product
therefore copied the files and left them where they were. The executor removes the items of the
selection now, and the whole directory when the job is not limited. The test
`basic_operations` proves it: the source of the move is in the trash and the target holds the
content.

118. **The cue of the job carried neither the bytes nor the item that was working.** The
progress of a job knows the bytes that are done, the bytes that have to be done and the name of
the current item since FR-22g — the fields were in the structure of the progress. The row of the
list of the surface knew the number of the items, the rate and the estimate, and not the rest.
The row carries the bytes and the name of the item now, and the adapter of the desktop hands
them over. The test `job_cue_shows_the_state` reads the six values of the criterion.

119. **Nine criteria of the configuration, of the operations and of the surface stood on "NOT
RUN" with an implementation that has been there for a long time.** The switches of the six rules
of section 9.7, the profiles `standard` and `corporate`, the three guarantees that no switch can
break, the contrast ratio of the theme and the comparison of two directories — all of it is in
the crates. The nine tests of this round close AC-M1-09, AC-M2-34, AC-M2-42, AC-M2-43, AC-M2-45,
AC-M2-12 and AC-M2-17, and AC-M1-05 and AC-M1-11 stand on a measured half, because their manual
part needs a machine with a display.

120. **The registry of the container was older than the lock file of the workspace.** The cache
held `ab_glyph 0.2.32`, the lock file names `0.2.33`, and every build with the flag `--offline`
failed with the message that the package `bitflags` was not found. The cache of the workspace
lies in `/workspace/cargo-home` and has to be copied to the local directory
`/tmp/cargo-central` — 1.2 GB over the network of the container, and it takes more than four
minutes. A build without the flag `--offline` fetches what is missing and is the way out of the
hole.

121. **The profile system did not exist at all, and two criteria said that it arrives in M2.**
AC-M2-22 (FR-142) and AC-M2-24 (FR-144) read "NOT RUN — the profile resolution arrives in M2;
`crates/phaircommander-config` has no profile section yet". The crate really had no profile section:
not one line of Rust, not one struct. The files under `config/profiles/` were there and the gate read
them, but nothing could load them, resolve them or export them — the two shipped profiles were a
document that the product could not read. The module `crates/phaircommander-config/src/profile.rs`
and its resolution `crates/phaircommander-config/src/profile/resolve.rs` exist now, and they write the
order of the specification (section 7.3) down as code: the built-in default of the active context, then
the profile, then the per-command overrides of that profile, then the per-platform override. The last
step wins, so one file can behave differently on a television and on a desktop. The two integration
tests — `profile_per_platform_and_context` and `profile_round_trip` — are green. A profile with a key
that the schema does not know is refused, and the exported document carries no path and no credential.
The surface of the application does not read the profile yet; the switch in the settings arrives with
the settings surface, and the criteria AC-M2-19 to AC-M2-21 say that.
The lesson is the one of the two previous rounds: a reason of "NOT RUN" has to name what is missing,
and here the whole feature was missing.
122. **The criteria of the localisation blamed a milestone that had already been worked on.**
AC-M2b-04 (FR-122) and AC-M2b-05 (FR-123) read "NOT RUN — the milestone M2b has not started; the
test does not exist yet and is part of its work packages". The crate of the localisation carried the
lookup, the fallback chain and the formats of a locale since it was written, and the gate of the key
sets stood on three complete catalogues. What was missing was the proof: the shipped catalogues carry
every key in every language, so the fallback to English cannot be shown with them. The crate can now
build a catalogue out of a source, and the test `a_missing_key_in_german_falls_back_to_the_english_text`
uses such a catalogue. The second test found a real defect: the empty key produced an empty text, and
a label that is empty cannot be diagnosed — the lookup answers it with a question mark now. The reason
of the two criteria was wrong, and the milestone was further along than the document said.
123. **The metadata view of the viewer did not exist.** AC-M1-35 (FR-55) read "NOT RUN — the viewer
knows the size and the time of a file since M1; what is missing is the test that reads the metadata of
a file of a known size". The viewer knew the size and the time, but it had no metadata at all, and the
checksum was nowhere: the criterion names a checksum that an independent tool computes for the same
file, and the product had no checksum to compare it with. The module
`crates/phaircommander-viewer/src/metadata.rs` was written for it, and the checksum is a SHA-256 — the
value that `sha256sum` prints on a Linux machine and `shasum -a 256` prints on a macOS machine. The
test compares the value of the product with the value of the tool for the same content, and the value
is written down in the test next to the command that produced it.
124. **The viewer knew five image formats and no size of an image.** AC-M1-33 (FR-53) names a test that
opens one file per format — PNG, JPEG, GIF, WebP, BMP and TIFF — and asserts the detected format
and the dimensions of the picture. The test did not exist, and the reason of the "NOT RUN" named
only the missing test; the deeper gap was in the product: the viewer recognised five formats, knew
no size of any picture, and refused the TIFF that the criterion names beside the other five. The
module `crates/phaircommander-viewer/src/image/dimensions.rs` reads the size out of the head of the
file, and every format keeps it in its own place: the PNG in the block of the head, the GIF in two
bytes each, the bitmap in two different headers, the JPEG in a marker that may lie anywhere in the
head, the WebP in its first block, the TIFF in a list of tags that may stand in either of the two byte
orders. The six pictures of the test are real files that came with the repository, so that the test
needs no tool of its own. The lesson is the one of the third round: a criterion names a test — and
the test of the criterion often names a product that is missing as well.
125. **A test of the queue raced with the worker, and the night run caught it.** The pipeline of the
commit `049f256` ended with 11 of 12 jobs: the night run failed with the message "the change
destination is not allowed while the job is done". The test built the queue with one worker and
then changed the target of the job — but a change of the target is only allowed while the job
waits (FR-22k), and the worker had carried the job out in the meantime. On the machine of the
developer the test passed, because the worker was slower than the test; the race shows itself only
on a fast machine, and the night run is the job that shows it. The queue of that test now gets no
worker at all, so that the job waits for sure; thirty runs of the crate in a row are green. The
lesson is the one of the first round: a test that wants a job in the state *waiting* must not race
against a worker.
126. **The limit of the reports of the cue had no counter, and four criteria had no test.** Four criteria
of the queue stood on "NOT RUN" with the reason that the test was missing: the rate of the cue (NFR-09b),
the thread of the interface that a copy may not block (FR-21, NFR-09) and the target of an operation
(FR-16). The tests are written now, and the test of the rate showed what was missing in the product:
the queue did pass on at most ten reports per second, but **nothing counted them**. A limit that cannot
be counted cannot be watched — the interface had no way to tell a job that reports often from a job
that reports rarely, and a test could only measure the rate with a clock in its hand. The state of a
job carries the two counters now: the reports that the queue passed on and the reports that it
dropped. The other three tests needed no change in the product: the work of the operations already
ran on the threads of the queue, and the operation already named its target.
127. **The action sets of the five contexts were not identical, and the gate allowed it.** AC-M1-43
(FR-101) stood on "NOT RUN" with the reason that the pointer, the touch and the controller bindings would
arrive with the interaction contexts in M2 and M8 — the file carried all five contexts since M4. The test
of the criterion compared the five action sets and found the difference: the action that opens the palette
existed only in the contexts of the remote control and of the gamepad, because the palette was understood
as the substitute for the function keys of a device that has none. FR-101 asks that all five contexts reach
the same actions, and the palette is an action like any other — the user of a desktop may open it too.
The palette now opens with `F1` on the keyboard and on the pointer, with a swipe upwards with the finger,
and with the `Menu` key on the remote control and on the gamepad. The gate of the bindings carries no
exception for the surface actions any more: an action that exists in one context only makes the gate red,
and the negative run proves it.
**The second half of the criterion found three shared bindings.** The test that resolves the binding of
every action in every context found that three bindings are shared by two actions: `F3` (the panel, the
viewer and the rename dialog), `Shift+F3` (the viewer and the rename dialog) and the **double click**
(the panel opens the file, the viewer closes itself). The two first are documented since M1; the third was
not — the reference names it now, and both tests carry the list.

128. **The order of the entries and the columns of the file list were settings that nobody
could reach.** FR-17 names the column set as a decision of the user and FR-18 names the order of
the entries, and both stood on "NOT RUN" with the reason that the configuration crate had no
section for them. The section did not exist — the file of the settings knew the arrangement of
the two panels and the behaviour of the right mouse button, and nothing about the way the entries
of a list are ordered or about the columns that a list shows. A user who wanted the entries by
size and descending had nowhere to write it down.
The section exists now: `config/defaults.toml` carries `sort`, `sort_direction` and `columns` in
the section `[panels]`, the configuration crate knows them as typed values — a name that does not
exist is refused with the name of the field in the message — and the composition root hands the
order and the columns to the panels of the surface. The gate of the configuration holds the file
and the schema to each other, and the settings are read nowhere no more.

**The tab that was closed came back empty.** The panel remembered the tab that was shown, but not
the tabs that were closed: a tab that was closed left the panel, and opening a new tab began at
the path of the tab that was shown. The panel keeps the closed tabs now, and the action
`panel.tab.reopen` opens the one that was closed last — with its path, its order, its view, its
cursor, its marks and its filter (FR-12). The binding is `Ctrl+Shift+T` in the keyboard context,
the convention of the browser, and the palette reaches it on the finger, on the remote control and on
the gamepad.

129. **The program could not be watched at all.** Four acceptance criteria of the milestones M0 and M2 look
at the running program: the number of the sockets of the start-up (AC-M0-02, AC-M2-41), the request for
administrator rights (AC-M2-39) and the places the program writes (AC-M2-40). All four stood on "NOT RUN"
with the reason that the window needs a display server — and the machine that runs the tests has none. The
program could therefore not be observed at all, and a program that nobody can observe cannot be proven to
be harmless.
The program has a headless run now. The argument `--headless` builds the same surface as the window, draws
one frame without a display server, announces itself with the line `ready` and waits for the end of the
input. It is the same program — the same composition root, the same configuration, the same rules — and
nothing that exists only for the picture. Four tests look at the running process: the sockets it opens
(counted on Linux through `/proc`, proven from the sources on every platform), the user it runs under (the
number of `/proc/<pid>/status` on Linux, the owner of the file that it wrote on the other systems), the
words with which it asks for something, and the files it writes (every directory that may be written into
is redirected into a directory of the test, and the test prints every path it has seen).
**Two things stay open, and they are named as such.** A write outside of the redirected directories cannot
be observed, because a test cannot watch the whole machine; and on Windows the directory of the
configuration cannot be redirected at all, because the known folders of the system decide the place. The
criterion AC-M2-40 therefore stands on PARTIAL and not on PASS, and the test says on that platform what it
can see and what it cannot.

**The first version of the test of the elevation was wrong, and the program said so.** The test looked for
the word "administrator" in the output of the program and went red — on the description of the rule "no
elevation: the application never asks for administrator rights". Those words belong to the rule and are no
request; a request looks like a command of the system that asks for more rights than the user has. The
test looks for the words of a request now, and the texts of the rules stay as they are.

**The test of the elevation looked at too little.** The first version read the output of the program
only up to the line `ready`, because that line is what the test waits for. A request that the program
sends later — after it has announced itself — was invisible: the negative proof of the test (the program
prints a request for rights) stayed green. The test reads the whole output now, the negative proof is
red, and the proof is part of the description of this round.

130. **The first frame without a window stopped the program.** egui hands the deltas of the textures to the
caller, and a delta that is dropped without being applied stops the program ("Dropped TexturesDelta with 1
unapplied deltas"). The window never noticed it, because eframe owns the window and applies them there; the
headless run has no window and nobody applied them. The headless run clears the deltas now — the textures
belong to a window that is not there.

**The rules of section 9.7 were carried by the code, but nobody had proven that a switched-off rule stays
switched off.** AC-M2-44 stood on "NOT RUN" with the reason that the tests did not exist. The rules were
there: the copy has a policy with the two switches of the checksum and of the symbolic link, the viewer has
the rule of the reading on demand, and the listing has the rule of the reading before it is shown. What was
missing was the proof that a switch in the state `false` means that the rule is not executed at all. Two
tests carry it now. The test of the operations proves the effect — with the switch of the checksum off the
copy compares no checksum, with the switch of the symbolic link off the link stays a link — and the test of
the application proves the way there: the switches of the file of the settings reach the copy, the viewer
and the listing.

**The browsing of an archive had no test, and the test could not stand in the crate of the viewer.** The
criterion AC-M1-34 named `cargo test -p phaircommander-viewer --test archive_browsing` — but no crate below
`crates/` may depend on a sibling (ADR-0001), and the test needs the crate of the archives as well as the
browsing of the application. The test therefore lives in the application, and the criterion names the
command that runs it. It lists the three entries of a ZIP file, takes one entry out of it with its content
and proves that the bytes of the archive on the disk are the same before and after the browsing.

131. **The row of the criterion AC-M1-36 broke the table of the acceptance — this claim was wrong and is corrected here.** The claim of the ninth round was that the vertical bars of the search command ended the cell of the table and that every tool that reads the table read the criterion with two columns more than it has. The measurement of 21.12.2026 shows the opposite: the bars of the command were escaped, and the gate `scripts/check-acceptance-ids.py` splits the cells on the pattern that a bar counts only when no backslash stands in front of it. An escaped bar therefore stays inside the cell, and the row was never broken. The own text of the finding named the escaped bars and contradicted itself. The row has been rewritten in the meantime and names the gate instead of the command, so that the criterion is read today as it is.

132. **Two agreements of the repository had no gate.** The consistency gates compare the files of the repository
with each other, and two comparisons were missing. The first: the defaults of the keys in the code are generated
from the file of the settings, and nothing compared the generated file with the source of the generation — the
file could be stale, and nobody would have noticed until a binding did not work. The generator could prove that
already (`--check`), but no gate used the flag. The second: the viewer reads and nothing else (FR-59), and
nothing searched the crate of the viewer for a write path. The gate `scripts/check-viewer-read-only.py` reads
every source file of the crate and names every write path — and it leaves the test modules alone, because the
tests of the crate write their own files. Both gates stand in the collection of the consistency gates, both run
in every job of the matrix, and both have their negative case: the negative run breaks the generated file and
puts a write path into the viewer, and both gates turn red.

133. **The about dialog of FR-60 did not exist.** The criterion AC-M2-15 stood on "NOT RUN" with the reason that
the dialog of the about does not exist, and the reason was true: the catalogue of the actions held no command that
opens such a dialog, and the interface crate held no module for it. The dialog exists since 21.12.2026 — the
action `app.about` opens it, and the lists of the formats come from the enumerations of the viewer crate and of
the archive crate instead of from a list that was written by hand. The test `the_about_dialog_names_the_formats`
proves that the dialog names every format of the enumerations and nothing else. What the test cannot replace is
the count in the running window, because the environment of this round has no display: the criterion AC-M2-15
therefore stands on a measured half and not on a pass.

134. **The tree of the dependencies carried a copyleft crate, although the specification excludes every copyleft
dependency.** Section 9.6 of the specification and NFR-18 forbid a copyleft dependency, and the configuration of
the licences allowed the licence MPL-2.0 on purpose — the crate `option-ext` came with `dirs` and carries that
licence. The contradiction was resolved in the direction of the specification: the exception was withdrawn and the
dependency was removed. The crate of the platform computes the directories of the system itself now
(`platform/phaircommander-platform/src/directories.rs`), so that the tree holds no crate with the licence
MPL-2.0 and `cargo deny check` is green with that licence forbidden.

## 6. The rules that follow from this milestone

These rules came out of the errors. They stand here, because the next time they are just as easy to
break:

| Rule | Why |
|---|---|
| **A check that fails for a reason of its environment is a check that does not run.** The licence check failed with the message of a lock file that NFS cannot hold, and the failure was read as a problem of the lock. A check that reports a reason of the environment has to be made to report the result, or it has to be called with another tool. |
| **One single cargo process in the workspace.** Every agent gets a `CARGO_HOME` and a `CARGO_TARGET_DIR` of its own on local disk. | Three gigabytes of RAM. Two builds at the same time kill both — and the agent then waits for an answer that never comes. |
| **The negative test builds into a target directory of its own.** | A test binary carries the path of the repository it was built in. A binary from the copy looks for the configuration of the copy — and that is gone when the script ends. |
| **The agents do not build.** They write, the lead instance builds and checks. | A build in a foreign directory eats 1 to 5 GB and blocks the NAS volume on which the repository lies. |
| **After every milestone the disk is cleaned.** | At the end of that day there were 20 GB of target directories in `/tmp`. |
| **After every `git reset` the executable bit is restored.** | `./scripts/restore-executable-bits.sh` — the way that writes the content does not carry the mode. |
| **Every cargo call gets `< /dev/null`.** | The standard input of the shell carries the output of the previous command, and `rustc -` reads it as Rust source. |
| **A gate that was never red is a wish.** | Every new gate belongs into `check-gates-negative.sh`, with a built-in defect. |
| **The documentation of the repository is English.** The German editions of the user guide are a product feature, not an exception to the rule. | The specification, the roadmap and the code speak one language. A second language in the documentation doubles the work and the drift. |

## 7. What comes next

| # | What | Why |
|---|---|---|
| 1 | The manual protocol of M1 on a macOS machine | The sandbox has a Linux system and no screen. The acceptance needs this protocol, otherwise M1 stays open |
| 2 | The benchmarks of NFR-02, NFR-03, NFR-06, NFR-08 and NFR-09a | They were measured on the machine of the developer on 15.12.2026 and the criteria stand in `docs/ACCEPTANCE-CRITERIA.md`. What is missing is the number of the machine of the CI, which is a quieter one than the shared volume of the developer |
| 3 | The third language as a product promise | The French catalogue exists and is complete, and it proves that a new language needs no change of the code. What is missing is the decision of the owner, whether the French version is shipped and maintained. |
| 4 | The layout of the finger in M4 | The interface of the telephone stacks the panels, the rows are 44 points high, the dialogs come as a sheet from the bottom, and there is no hover |
| 6 | The milestone M3 — Windows, Linux, BSD | The first milestone that runs on another platform. First the questions of the portability: the separator of the paths, the long paths under Windows, the key binding per platform and the matrix of the CI |

## 8. The questions that need a decision

| Question | State |
|---|---|
| How does the manual protocol run on a real macOS machine? | The sandbox has a Linux system and no screen. The acceptance of M1 needs this protocol. |
| Which certificates sign the binaries? | Windows needs a code-signing certificate, macOS a Developer ID. Both cost money and need a decision of the owner. |
| The target directory of the tests lies on a NAS volume | Every build pays the latency of the volume. A local storage would be faster — if the sandbox offers it. |
| The release plan was contradictory | Linux with Alpha 2 and Windows with Beta 1 — although both ports belong to M3. Corrected on 25.10.2026: Alpha 1, Alpha 2 and Beta 1 ship macOS, Beta 2 ships all five desktop platforms |
| The property test of the rename (FR-33) | The specification names it expressly. It is the last missing test of the acceptance of M1. |
| Should the extension be a feature? | **No**, decided on 25.10.2026: the extension stays a hint. The magic bytes decide. A file that is called `.zip` and is no ZIP shall be recognised as what it is. |
| Encrypted containers (FR-68) | Not touched. The milestone M1 covers the unencrypted formats; the encrypted ones come with the handling of the passwords. |

---

*The state of this document belongs to the commit in the headline. Whoever carries it forward
updates the headline with it.*
