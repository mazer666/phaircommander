// SPDX-License-Identifier: AGPL-3.0-or-later
//! The acceptance of the plan of a synchronisation.
//!
//! WHAT: the test builds the plan of a synchronisation and compares the
//!       result with what the plan promises: one entry per file, the state
//!       of every file, and no data that moved before the plan was
//!       confirmed.
//! WHY: the criterion AC-M2-08 of the acceptance names this test. The
//!       synchronisation (FR-22f) produces a plan before it moves
//!       anything, and the plan has to name the state of every file. A
//!       plan that moves data while it is built is not a plan.
//! EXAMPLE:
//! cargo test -p phaircommander-ops --test synchronisation_produces_a_plan -- --exact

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

/// Builds a file system with a source tree and a destination tree.
fn medium() -> FakeFileSystem {
    let fs = FakeFileSystem::new();
    fs.write_file(Path::new("/photos/same.txt"), b"the same content")
        .unwrap_or_else(|error| panic!("the file could not be written: {error}"));
    fs.write_file(Path::new("/photos/other.txt"), b"another content")
        .unwrap_or_else(|error| panic!("the file could not be written: {error}"));
    fs.write_file(Path::new("/backup/same.txt"), b"the same content")
        .unwrap_or_else(|error| panic!("the file could not be written: {error}"));
    fs.write_file(Path::new("/backup/older.txt"), b"an older content")
        .unwrap_or_else(|error| panic!("the file could not be written: {error}"));
    fs
}

/// The state of the entry of the given name.
fn state_of(plan: &phaircommander_ops::sync::SyncPlan, name: &str) -> SyncState {
    plan.entries()
        .iter()
        .find(|entry| entry.relative_path == Path::new(name))
        .unwrap_or_else(|| panic!("the plan holds no entry {name:?}"))
        .state
}

#[test]
fn the_plan_holds_one_entry_per_file_with_its_state() {
    // arrange
    let fs = medium();

    // act
    let plan = build_plan(
        &fs,
        Path::new("/photos"),
        Path::new("/backup"),
        CopyMode::SyncPreview,
    )
    .unwrap_or_else(|error| panic!("the plan could not be built: {error}"));

    // assert
    // WHY: every file of both trees stands in the plan with the state
    //       that names its relation to the other side.
    assert_eq!(state_of(&plan, "same.txt"), SyncState::Identical);
    assert_eq!(
        state_of(&plan, "other.txt"),
        SyncState::MissingInDestination
    );
    assert_eq!(state_of(&plan, "older.txt"), SyncState::ExtraInDestination);
    assert_eq!(plan.entries().len(), 3);
}

#[test]
fn the_plan_carries_the_size_and_the_time_of_both_sides() {
    // arrange
    let fs = medium();

    // act
    let plan = build_plan(
        &fs,
        Path::new("/photos"),
        Path::new("/backup"),
        CopyMode::SyncPreview,
    )
    .unwrap_or_else(|error| panic!("the plan could not be built: {error}"));

    // assert
    let entry = plan
        .entries()
        .iter()
        .find(|entry| entry.relative_path == Path::new("other.txt"))
        .unwrap_or_else(|| panic!("the plan holds no entry for the file"));
    assert_eq!(entry.source_size, Some(15));
    assert_eq!(entry.destination_size, None);
    assert!(entry.source_modified.is_some());
}

#[test]
fn no_data_moves_before_the_plan_was_confirmed() {
    // arrange
    let fs = medium();
    let mut context = context();

    // act — the plan is built and the user does not confirm it
    let plan = build_plan(
        &fs,
        Path::new("/photos"),
        Path::new("/backup"),
        CopyMode::SyncPreview,
    )
    .unwrap_or_else(|error| panic!("the plan could not be built: {error}"));

    // assert
    // WHY: the file that exists only in the source is still missing in the
    //       destination, and the file that exists only in the destination is
    //       still there.
    assert!(!fs.exists(Path::new("/backup/other.txt")));
    assert!(fs.exists(Path::new("/backup/older.txt")));
    assert!(fs.exists(Path::new("/photos/other.txt")));

    // act — the operation runs without the confirmation
    let refused = execute_sync(&fs, &plan, Approval::Withheld, &mut context);

    // assert
    assert!(refused.is_err(), "{refused:?}");
    assert!(!fs.exists(Path::new("/backup/other.txt")));
    assert!(fs.exists(Path::new("/backup/older.txt")));
}
