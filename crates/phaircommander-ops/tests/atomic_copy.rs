// SPDX-License-Identifier: AGPL-3.0-or-later
//! The acceptance of the atomic copy.
//!
//! WHAT: the test copies a file in the atomic mode and compares the
//!       result with what the mode promises: the target is written only
//!       after the comparison of the checksums, and no temporary file is
//!       left behind.
//! WHY: the criterion AC-M2-06 of the acceptance names this test. The
//!       atomic mode (FR-22d) writes to a temporary file next to the
//!       target, verifies it and renames it into place. A copy that writes
//!       the target first leaves a half written file behind when the
//!       machine dies in the middle of the copy.
//! EXAMPLE:
//! cargo test -p phaircommander-ops --test atomic_copy -- --exact

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::Path;
use std::sync::Arc;

use phaircommander_ops::copy::{CopyMode, CopyPolicy, copy_one_file};
use phaircommander_ops::edit::JobControl;
use phaircommander_ops::fake_fs::FakeFileSystem;
use phaircommander_ops::progress::{JobContext, ProgressSink, ProgressUpdate};

/// The sink that throws the reports of the job away.
struct Silent;

impl ProgressSink for Silent {
    fn report(&mut self, _update: ProgressUpdate) {}
}

/// Builds a context for a job that runs without a queue.
fn context() -> JobContext {
    JobContext::new(Arc::new(JobControl::new()), Box::new(Silent))
}

/// The names of the files that lie in the given directory.
fn names_in(fs: &FakeFileSystem, directory: &str) -> Vec<String> {
    fs.read_dir(Path::new(directory))
        .unwrap_or_else(|error| panic!("the directory {directory} could not be read: {error}"))
        .into_iter()
        .map(|entry| entry.name)
        .collect()
}

#[test]
fn the_atomic_copy_writes_the_target_and_leaves_no_temporary_file_behind() {
    // arrange
    let fs = FakeFileSystem::new();
    fs.write_file(Path::new("/photos/a.txt"), b"payload")
        .unwrap_or_else(|error| panic!("the file could not be written: {error}"));
    let mut context = context();

    // act
    let result = copy_one_file(
        &fs,
        Path::new("/photos/a.txt"),
        Path::new("/backup/a.txt"),
        CopyMode::Atomic,
        &CopyPolicy::strict(),
        &mut context,
    );

    // assert
    let bytes = result.unwrap_or_else(|error| panic!("the copy failed: {error}"));
    assert_eq!(bytes, 7);
    assert_eq!(
        fs.read_file(Path::new("/backup/a.txt")).unwrap(),
        b"payload"
    );
    // WHY: the temporary file sits next to the target and is renamed into
    //       place — the directory of the target holds the one file.
    assert_eq!(names_in(&fs, "/backup"), vec!["a.txt"]);
}

#[test]
fn the_atomic_copy_verifies_the_temporary_file_before_it_renames_it() {
    // arrange
    let fs = FakeFileSystem::new();
    fs.write_file(Path::new("/photos/a.txt"), b"payload")
        .unwrap_or_else(|error| panic!("the file could not be written: {error}"));
    fs.corrupt_next_copy();
    let mut context = context();

    // act
    let result = copy_one_file(
        &fs,
        Path::new("/photos/a.txt"),
        Path::new("/backup/a.txt"),
        CopyMode::Atomic,
        &CopyPolicy::strict(),
        &mut context,
    );

    // assert
    // WHY: a comparison that fails ends the copy. The target keeps the
    //       content it had before, and the temporary file is removed.
    assert!(result.is_err(), "{result:?}");
    assert!(!fs.exists(Path::new("/backup/a.txt")));
    let names = names_in(&fs, "/backup");
    assert!(
        names.is_empty(),
        "the directory of the target holds {names:?} — the temporary file was not removed"
    );
}
