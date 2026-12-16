// SPDX-License-Identifier: AGPL-3.0-or-later
//! The acceptance of the atomic rename of a selection.
//!
//! WHAT: the test renames five files of which the third cannot be renamed,
//!       and it reads the names of the five files afterwards.
//! WHY:  the criterion AC-M2-12 names this test. A rename of a selection is
//!       one act: either every file of the selection carries its new name or
//!       none of them does. A rename that renames four files and then fails
//!       leaves the user with a directory that nobody can read (FR-41).
//! EXAMPLE:
//! cargo test -p phaircommander-ops --test rename_is_atomic_per_selection -- --exact

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};
use std::sync::Arc;

use phaircommander_ops::edit::JobControl;
use phaircommander_ops::fake_fs::FakeFileSystem;
use phaircommander_ops::port::{EntryKind, FileSystem};
use phaircommander_ops::progress::{JobContext, ProgressSink, ProgressUpdate};
use phaircommander_ops::rename::{RenamePair, execute_renames};

/// The sink that throws the reports of the job away.
struct Silent;

impl ProgressSink for Silent {
    fn report(&mut self, _update: ProgressUpdate) {}
}

/// Builds the context of a job that runs without a queue.
fn context() -> JobContext {
    JobContext::new(Arc::new(JobControl::new()), Box::new(Silent))
}

/// The five pairs of the selection.
fn pairs() -> Vec<RenamePair> {
    (0..5)
        .map(|index| {
            RenamePair::new(
                PathBuf::from(format!("/photos/file-{index}.txt")),
                PathBuf::from(format!("/photos/new-{index}.txt")),
            )
        })
        .collect()
}

#[test]
fn none_of_the_files_is_renamed_when_one_of_them_cannot() {
    // arrange
    let fs = FakeFileSystem::new();
    for index in 0..5 {
        fs.write_file(
            Path::new(&format!("/photos/file-{index}.txt")),
            format!("payload {index}").as_bytes(),
        )
        .unwrap_or_else(|error| panic!("the file could not be written: {error}"));
    }
    // WHY: the third file cannot be renamed, because the name it should
    //       receive is the name of a directory.
    fs.create_dir_all(Path::new("/photos/new-2.txt"))
        .unwrap_or_else(|error| panic!("the directory could not be created: {error}"));
    let mut context = context();

    // act
    let result = execute_renames(&fs, &pairs(), &mut context);

    // assert
    // WHY: the job reports the error and no partial success.
    assert!(result.is_err(), "{result:?}");
    // WHY: and none of the five files carries its new name. The name of
    //       the third file is the name of a directory, and that directory is
    //       still a directory — no file was written under that name.
    for index in 0..5 {
        assert!(
            fs.exists(Path::new(&format!("/photos/file-{index}.txt"))),
            "file-{index}.txt should still carry its old name"
        );
        assert_ne!(
            fs.kind_of(Path::new(&format!("/photos/new-{index}.txt"))),
            Some(EntryKind::File),
            "new-{index}.txt should not be a file"
        );
    }
}

#[test]
fn every_file_is_renamed_when_none_of_them_cannot() {
    // arrange
    let fs = FakeFileSystem::new();
    for index in 0..5 {
        fs.write_file(
            Path::new(&format!("/photos/file-{index}.txt")),
            format!("payload {index}").as_bytes(),
        )
        .unwrap_or_else(|error| panic!("the file could not be written: {error}"));
    }
    let mut context = context();

    // act
    let result = execute_renames(&fs, &pairs(), &mut context);

    // assert
    assert_eq!(result.unwrap_or_default(), 5);
    for index in 0..5 {
        assert!(!fs.exists(Path::new(&format!("/photos/file-{index}.txt"))));
        assert!(fs.exists(Path::new(&format!("/photos/new-{index}.txt"))));
    }
}
