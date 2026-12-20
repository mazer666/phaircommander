// SPDX-License-Identifier: AGPL-3.0-or-later
//! A rule that is switched off is not executed at all.
//!
//! WHAT: the test copies a file and a tree with every rule of the security
//!       section in the state false and in the state true, and it counts
//!       what the copy actually did.
//! WHY: NFR-31 (AC-M2-44) — a rule that is switched off must not be executed
//!       at all, not merely be ignored in the report. The difference is
//!       visible: a comparison of the checksums that is switched off reads
//!       the target no second time, and a symbolic link that is not
//!       dereferenced arrives in the target as a link. A switch that only
//!       changes the message would look the same in the interface and would
//!       still cost the time and the volume that the rule was meant to save.
//!
//! EXAMPLE:
//! ```text
//! cargo test -p phaircommander-ops --test a_switched_off_rule_is_never_executed -- --exact
//! ```

#![allow(clippy::unwrap_used, clippy::expect_used)]

use phaircommander_ops::copy::{CopyMode, CopyPolicy, CopyRequest, execute_copy};
use phaircommander_ops::edit::JobControl;
use phaircommander_ops::fake_fs::FakeFileSystem;
use phaircommander_ops::progress::{JobContext, ProgressSink, ProgressUpdate};
use std::path::Path;
use std::sync::Arc;

/// A sink that throws the reports away.
struct Silent;

impl ProgressSink for Silent {
    fn report(&mut self, _update: ProgressUpdate) {}
}

/// The context of a job that nobody watches.
fn context() -> JobContext {
    JobContext::new(Arc::new(JobControl::new()), Box::new(Silent))
}

/// The source of the test: one file and one symbolic link that points at it.
fn source(fs: &FakeFileSystem) {
    fs.write_file(Path::new("/photos/notes.txt"), b"the content of the file")
        .unwrap_or_else(|error| panic!("the file should be writable: {error:?}"));
    fs.write_symlink(
        Path::new("/photos/link.txt"),
        Path::new("/photos/notes.txt"),
    )
    .unwrap_or_else(|error| panic!("the link should be writable: {error:?}"));
}

/// The number of the checksums that the copy computed.
fn checksums_of_the_copy(rules: CopyPolicy) -> u64 {
    // arrange — a file that is copied with the mode that verifies.
    let fs = FakeFileSystem::new();
    source(&fs);
    let request = CopyRequest::new("/photos", "/backup/photos")
        .with_mode(CopyMode::Verified)
        .with_rules(rules);

    // act — the copy runs.
    let outcome = execute_copy(&fs, &request, &mut context())
        .unwrap_or_else(|error| panic!("the copy should run: {error:?}"));
    assert_eq!(outcome.errors.len(), 0, "{outcome:?}");
    assert_eq!(outcome.files_copied, 2, "{outcome:?}");

    // assert — the number of the comparisons of the checksum.
    fs.checksum_calls()
}

/// The kind of the entry that arrived in the target.
fn kind_in_the_target(rules: CopyPolicy) -> phaircommander_ops::port::EntryKind {
    // arrange — a tree with a symbolic link.
    let fs = FakeFileSystem::new();
    source(&fs);
    let request = CopyRequest::new("/photos", "/backup/photos")
        .with_mode(CopyMode::Quick)
        .with_rules(rules);

    // act — the copy runs.
    let outcome = execute_copy(&fs, &request, &mut context())
        .unwrap_or_else(|error| panic!("the copy should run: {error:?}"));
    assert_eq!(outcome.errors.len(), 0, "{outcome:?}");

    // assert — the kind of the link in the target.
    fs.kind_of(Path::new("/backup/photos/link.txt"))
        .unwrap_or_else(|| panic!("the link should be in the target"))
}

/// The rules of the copy that do not dereference a symbolic link.
fn without_dereferencing() -> CopyPolicy {
    CopyPolicy::new(true, false)
}

/// The rules of the copy that dereference a symbolic link.
fn with_dereferencing() -> CopyPolicy {
    CopyPolicy::new(true, true)
}

#[test]
fn the_comparison_of_the_checksums_is_not_executed_when_the_rule_is_off() {
    // act — the rule checksum_on_copy is in the state false.
    let ohne = checksums_of_the_copy(CopyPolicy::new(false, false));

    // assert — the target is not read a second time: the comparison of the
    // checksum is not executed at all.
    assert_eq!(
        ohne, 0,
        "the checksum was compared although the rule is off"
    );
}

#[test]
fn the_comparison_of_the_checksums_is_executed_when_the_rule_is_on() {
    // act — the rule checksum_on_copy is in the state true.
    let mit = checksums_of_the_copy(CopyPolicy::new(true, false));

    // assert — the file that was copied is compared once. The symbolic
    // link is copied as a link and carries no content of its own, so it is
    // not compared.
    assert_eq!(
        mit, 1,
        "the checksum was not compared although the rule is on"
    );
}

#[test]
fn a_symbolic_link_is_copied_as_a_link_when_the_rule_is_off() {
    // act — the rule follow_symlinks is in the state false.
    let kind = kind_in_the_target(without_dereferencing());

    // assert — the link arrives as a link.
    assert!(
        kind.is_symlink(),
        "the link should arrive as a link, but it arrived as {kind:?}"
    );
}

#[test]
fn a_symbolic_link_is_dereferenced_when_the_rule_is_on() {
    // act — the rule follow_symlinks is in the state true.
    let kind = kind_in_the_target(with_dereferencing());

    // assert — the link arrives as a file.
    assert!(
        !kind.is_symlink(),
        "the link should be dereferenced, but it arrived as {kind:?}"
    );
}

#[test]
fn the_policy_shows_the_value_of_every_rule() {
    // arrange
    let aus = without_dereferencing();
    let an = with_dereferencing();

    // assert — the values of the switches stand in the policy.
    assert!(aus.verifies_checksums());
    assert!(!aus.follows_symlinks());
    assert!(an.verifies_checksums());
    assert!(an.follows_symlinks());
}
