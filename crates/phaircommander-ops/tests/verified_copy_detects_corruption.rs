// SPDX-License-Identifier: AGPL-3.0-or-later
//! The acceptance of the verification of a copy.
//!
//! WHAT: the test copies a file with a source implementation that writes
//!       damaged bytes into the target, and it compares the result with
//!       what the verified mode promises.
//! WHY: the criterion AC-M1-10 of the acceptance names this test. The
//!       verified mode (FR-22c) compares the checksum of the source with
//!       the checksum of the target after the copy. A copy that writes a
//!       damaged file and reports success is worse than a copy that fails:
//!       the user believes that the file is safe, and it is not.
//! EXAMPLE:
//! cargo test -p phaircommander-ops --test verified_copy_detects_corruption -- --exact

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::Path;
use std::sync::Arc;

use phaircommander_ops::copy::{CopyMode, CopyPolicy, copy_one_file};
use phaircommander_ops::edit::JobControl;
use phaircommander_ops::error::OpError;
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

#[test]
fn a_verified_copy_whose_destination_differs_ends_in_the_error_of_the_checksum() {
    // arrange
    // WHY: the file system writes the wrong bytes — the same length, one
    //       byte flipped. That is the case the mode exists for.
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
        CopyMode::Verified,
        &CopyPolicy::strict(),
        &mut context,
    );

    // assert
    let error = match result {
        Err(error) => error,
        Ok(bytes) => panic!("the copy should have failed, but it wrote {bytes} bytes"),
    };
    assert!(
        matches!(error, OpError::ChecksumMismatch { .. }),
        "the error should name the checksum: {error:?}"
    );
}

#[test]
fn an_intact_copy_in_the_same_mode_ends_in_the_state_done_with_no_error() {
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
        CopyMode::Verified,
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
}
