// SPDX-License-Identifier: AGPL-3.0-or-later
//! The acceptance of the plan of the mode "sync-mirror".
//!
//! WHAT: the test builds the plan of the mode "sync-mirror" for a
//!       destination that holds a file the source does not have, and it
//!       compares the result with what the mode promises: the plan names
//!       the deletion before it runs, and the file is gone only after the
//!       plan was confirmed.
//! WHY: the criterion AC-M2-07 of the acceptance names this test. The
//!       mode "sync-mirror" makes the destination an exact copy of the
//!       source, and it is the only mode that deletes. A deletion that
//!       happens while the plan is built takes a file away that the user
//!       never saw disappear.
//! EXAMPLE:
//! cargo test -p phaircommander-ops --test sync_mirror_plan_lists_the_deletion -- --exact

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::Path;
use std::sync::Arc;

use phaircommander_ops::copy::CopyMode;
use phaircommander_ops::edit::JobControl;
use phaircommander_ops::fake_fs::FakeFileSystem;
use phaircommander_ops::progress::{JobContext, ProgressSink, ProgressUpdate};
use phaircommander_ops::sync::{Approval, SyncState, build_plan, execute_sync};

/// The sink that throws the reports of the job away.
struct Silent;

impl ProgressSink for Silent {
    fn report(&mut self, _update: ProgressUpdate) {}
}

/// Builds a context for a job that runs without a queue.
fn context() -> JobContext {
    JobContext::new(Arc::new(JobControl::new()), Box::new(Silent))
}

/// Builds a file system with the two files of the source and the three
/// files of the destination.
fn medium() -> FakeFileSystem {
    let fs = FakeFileSystem::new();
    fs.write_file(Path::new("/photos/a.txt"), b"the content of a")
        .unwrap_or_else(|error| panic!("the file could not be written: {error}"));
    fs.write_file(Path::new("/photos/b.txt"), b"the content of b")
        .unwrap_or_else(|error| panic!("the file could not be written: {error}"));
    fs.write_file(Path::new("/backup/a.txt"), b"the content of a")
        .unwrap_or_else(|error| panic!("the file could not be written: {error}"));
    fs.write_file(Path::new("/backup/b.txt"), b"the content of b")
        .unwrap_or_else(|error| panic!("the file could not be written: {error}"));
    fs.write_file(
        Path::new("/backup/obsolete.txt"),
        b"the content of an old file",
    )
    .unwrap_or_else(|error| panic!("the file could not be written: {error}"));
    fs
}

#[test]
fn the_plan_of_the_mode_names_the_deletion_and_the_file_stays_where_it_is() {
    // arrange
    let fs = medium();

    // act
    let plan = build_plan(
        &fs,
        Path::new("/photos"),
        Path::new("/backup"),
        CopyMode::SyncMirror,
    )
    .unwrap_or_else(|error| panic!("the plan could not be built: {error}"));

    // assert
    // WHY: the plan holds a deletion entry for the file that exists only
    //       in the destination, and the file is still there — the plan
    //       moves nothing.
    let deletions = plan.deletions();
    assert_eq!(deletions.len(), 1);
    assert_eq!(deletions[0].relative_path, Path::new("obsolete.txt"));
    assert_eq!(deletions[0].state, SyncState::ExtraInDestination);
    assert!(fs.exists(Path::new("/backup/obsolete.txt")));
}

#[test]
fn the_file_is_gone_only_after_the_plan_was_confirmed() {
    // arrange
    let fs = medium();
    let mut context = context();
    let plan = build_plan(
        &fs,
        Path::new("/photos"),
        Path::new("/backup"),
        CopyMode::SyncMirror,
    )
    .unwrap_or_else(|error| panic!("the plan could not be built: {error}"));

    // act
    let outcome = execute_sync(&fs, &plan, Approval::Granted, &mut context)
        .unwrap_or_else(|error| panic!("the synchronisation failed: {error}"));

    // assert
    assert!(!fs.exists(Path::new("/backup/obsolete.txt")));
    assert!(outcome.errors.is_empty(), "{:?}", outcome.errors);
}

#[test]
fn no_other_mode_holds_a_deletion() {
    // arrange
    let fs = medium();

    // act, assert
    // WHY: the mode "sync-mirror" is the only mode that deletes. Every
    //       other mode leaves the file alone, and the plan of those modes
    //       says so.
    for mode in [
        CopyMode::Quick,
        CopyMode::Verified,
        CopyMode::Atomic,
        CopyMode::SyncUpdate,
        CopyMode::SyncTwoWay,
    ] {
        let plan = build_plan(&fs, Path::new("/photos"), Path::new("/backup"), mode)
            .unwrap_or_else(|error| panic!("the plan could not be built: {error}"));
        assert!(
            plan.deletions().is_empty(),
            "the mode {mode:?} holds a deletion: {:?}",
            plan.deletions()
        );
    }
}
