// SPDX-License-Identifier: AGPL-3.0-or-later
//! The acceptance of the policies of a conflict.
//!
//! WHAT: the test copies a tree onto a tree that holds a file of the same
//!       name already and compares the result with what the four policies
//!       promise.
//! WHY: the criterion AC-M1-07 of the acceptance names this test. The
//!       policies of a conflict (FR-22) are ask, never, always and
//!       keep_both, and every one of them has to leave the directory in
//!       its own state. A policy that behaves like another one leaves the
//!       user with a file that he did not ask for.
//! EXAMPLE:
//! cargo test -p phaircommander-ops --test conflict_policies -- --exact

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::Path;
use std::sync::Arc;

use phaircommander_ops::copy::{CopyMode, CopyOutcome, CopyRequest, execute_copy};
use phaircommander_ops::edit::{ConflictPolicy, JobControl};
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

/// Builds a file system with a source tree and a target tree that holds a
/// file of the same name already.
fn medium() -> FakeFileSystem {
    let fs = FakeFileSystem::new();
    write_file(&fs, "/photos/a.txt", b"the new content");
    write_file(&fs, "/backup/a.txt", b"the old content");
    fs
}

/// Copies the source tree onto the target tree with the given policy.
fn copy_with(fs: &FakeFileSystem, policy: ConflictPolicy) -> CopyOutcome {
    let request = CopyRequest::new("/photos", "/backup")
        .with_mode(CopyMode::Quick)
        .with_policy(policy);
    let mut context = context();
    execute_copy(fs, &request, &mut context)
        .unwrap_or_else(|error| panic!("the copy failed: {error}"))
}

#[test]
fn every_policy_of_the_specification_exists_and_has_its_name() {
    // act
    let names = [
        ConflictPolicy::Ask.as_str(),
        ConflictPolicy::Never.as_str(),
        ConflictPolicy::Always.as_str(),
        ConflictPolicy::KeepBoth.as_str(),
    ];

    // assert
    assert_eq!(names, ["ask", "never", "always", "keep_both"]);
}

#[test]
fn the_policy_ask_leaves_the_existing_target_alone() {
    // arrange
    let fs = medium();

    // act
    let outcome = copy_with(&fs, ConflictPolicy::Ask);

    // assert
    // WHY: the policy asks the user, and nobody answered — the file that
    //       exists already keeps its content and the file is not copied.
    assert_eq!(
        fs.read_file(Path::new("/backup/a.txt")).unwrap(),
        b"the old content"
    );
    assert_eq!(outcome.files_copied, 0);
    assert_eq!(outcome.files_skipped, 1);
}

#[test]
fn the_policy_never_leaves_the_existing_target_alone() {
    // arrange
    let fs = medium();

    // act
    let outcome = copy_with(&fs, ConflictPolicy::Never);

    // assert
    assert_eq!(
        fs.read_file(Path::new("/backup/a.txt")).unwrap(),
        b"the old content"
    );
    assert_eq!(outcome.files_copied, 0);
    assert_eq!(outcome.files_skipped, 1);
}

#[test]
fn the_policy_always_replaces_the_existing_target() {
    // arrange
    let fs = medium();

    // act
    let outcome = copy_with(&fs, ConflictPolicy::Always);

    // assert
    assert_eq!(
        fs.read_file(Path::new("/backup/a.txt")).unwrap(),
        b"the new content"
    );
    assert_eq!(outcome.files_copied, 1);
}

#[test]
fn the_policy_keep_both_writes_a_name_that_does_not_exist_yet() {
    // arrange
    let fs = medium();

    // act
    let outcome = copy_with(&fs, ConflictPolicy::KeepBoth);

    // assert
    // WHY: the copy receives a name that no file carries yet, and the
    //       file that exists already keeps its content.
    assert_eq!(
        fs.read_file(Path::new("/backup/a.txt")).unwrap(),
        b"the old content"
    );
    assert_eq!(
        fs.read_file(Path::new("/backup/a (1).txt")).unwrap(),
        b"the new content"
    );
    assert_eq!(outcome.files_copied, 1);
}
