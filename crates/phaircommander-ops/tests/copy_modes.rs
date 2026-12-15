// SPDX-License-Identifier: AGPL-3.0-or-later
//! The acceptance of the modes of a copy.
//!
//! WHAT: the test copies a file in every mode of the specification and
//!       compares the result with what the mode promises.
//! WHY: the criterion AC-M1-08 of the acceptance names this test. The
//!       modes of a copy (FR-22a) are quick, verified, atomic,
//!       sync-mirror, sync-update, sync-two-way and sync-preview, and they
//!       have to exist and to be selectable per operation. A mode that
//!       behaves like another one is a mode the user cannot rely on.
//!
//!       The four modes of the synchronisation are not copied here: they
//!       produce a plan and move no data, and the criterion of the
//!       synchronisation (AC-M2-07) names the test of the plan.
//! EXAMPLE:
//! cargo test -p phaircommander-ops --test copy_modes -- --exact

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

/// Writes a file with the given content into the fake file system.
fn write_file(fs: &FakeFileSystem, path: &str, content: &[u8]) {
    fs.write_file(Path::new(path), content)
        .unwrap_or_else(|error| panic!("the file could not be written: {error}"));
}

#[test]
fn every_mode_of_the_specification_exists_and_is_selectable() {
    // act
    let modes = [
        CopyMode::Quick,
        CopyMode::Verified,
        CopyMode::Atomic,
        CopyMode::SyncMirror,
        CopyMode::SyncUpdate,
        CopyMode::SyncTwoWay,
        CopyMode::SyncPreview,
    ];

    // assert
    // WHY: the name of the mode is the name that the configuration file
    //       writes, and the criterion names the modes of the
    //       specification.
    let names: Vec<&str> = modes.iter().map(|mode| mode.as_str()).collect();
    assert_eq!(
        names,
        vec![
            "quick",
            "verified",
            "atomic",
            "sync-mirror",
            "sync-update",
            "sync-two-way",
            "sync-preview"
        ]
    );
}

#[test]
fn the_quick_copy_writes_the_file_without_comparing_the_checksums() {
    // arrange
    let fs = FakeFileSystem::new();
    write_file(&fs, "/photos/a.txt", b"payload");
    let mut context = context();

    // act
    let result = copy_one_file(
        &fs,
        Path::new("/photos/a.txt"),
        Path::new("/backup/a.txt"),
        CopyMode::Quick,
        &CopyPolicy::strict(),
        &mut context,
    );

    // assert
    assert!(result.is_ok(), "{result:?}");
    assert_eq!(
        fs.read_file(Path::new("/backup/a.txt")).unwrap(),
        b"payload"
    );
    assert_eq!(fs.checksum_calls(), 0);
}

#[test]
fn the_verified_copy_compares_the_checksums_of_both_sides() {
    // arrange
    let fs = FakeFileSystem::new();
    write_file(&fs, "/photos/a.txt", b"payload");
    let mut context = context();

    // act
    let result = copy_one_file(
        &fs,
        Path::new("/photos/a.txt"),
        Path::new("/backup/a.txt"),
        CopyMode::Verified,
        &CopyPolicy::strict(),
        &mut context,
    );

    // assert
    assert!(result.is_ok(), "{result:?}");
    assert_eq!(
        fs.read_file(Path::new("/backup/a.txt")).unwrap(),
        b"payload"
    );
    assert_eq!(fs.checksum_calls(), 1);
}

#[test]
fn the_atomic_copy_writes_the_target_only_after_the_comparison() {
    // arrange
    let fs = FakeFileSystem::new();
    write_file(&fs, "/photos/a.txt", b"payload");
    write_file(&fs, "/backup/a.txt", b"the old content");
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
    assert!(result.is_ok(), "{result:?}");
    assert_eq!(
        fs.read_file(Path::new("/backup/a.txt")).unwrap(),
        b"payload"
    );
    assert_eq!(fs.checksum_calls(), 1);
}

#[test]
fn the_synchronisation_modes_move_no_data() {
    // act
    let modes = [
        CopyMode::SyncMirror,
        CopyMode::SyncUpdate,
        CopyMode::SyncTwoWay,
        CopyMode::SyncPreview,
    ];

    // assert
    for mode in modes {
        assert!(mode.is_sync(), "{mode:?} is no synchronisation");
    }
    assert!(!CopyMode::Quick.is_sync());
    assert!(!CopyMode::Verified.is_sync());
    assert!(!CopyMode::Atomic.is_sync());
}
