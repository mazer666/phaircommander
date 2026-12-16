// SPDX-License-Identifier: AGPL-3.0-or-later
//! The acceptance of the comparison of two directories.
//!
//! WHAT: the test compares two directories that differ in the content, in
//!       the date and in the size of a file, and it reads the plan that the
//!       comparison produces.
//! WHY:  the criterion AC-M2-17 names this test. The comparison of two
//!       trees is the heart of the synchronisation, and it has to tell the
//!       three kinds of difference apart: a file that differs in its
//!       content, one that differs in its size and one that differs in its
//!       date (FR-79). A file that is the same on both sides is not
//!       reported at all.
//! EXAMPLE:
//! cargo test -p phaircommander-ops --test directory_comparison -- --exact

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::Path;
use std::time::{Duration, UNIX_EPOCH};

use phaircommander_ops::compare::{ComparisonDepth, compare_directories};
use phaircommander_ops::copy::CopyMode;
use phaircommander_ops::fake_fs::FakeFileSystem;
use phaircommander_ops::sync::{SyncPlanEntry, SyncState};

/// The time of the files that are the same on both sides.
fn same_moment() -> std::time::SystemTime {
    UNIX_EPOCH + Duration::from_secs(1_000)
}

/// Builds the two directories of the comparison.
fn two_directories() -> FakeFileSystem {
    let fs = FakeFileSystem::new();
    let moment = same_moment();

    // WHY: the file that differs in its content has the same size and the
    //       same date on both sides — only the bytes are different.
    fs.write_file_at(Path::new("/photos/content.txt"), b"aaaa", moment)
        .unwrap_or_else(|error| panic!("the file could not be written: {error}"));
    fs.write_file_at(Path::new("/backup/content.txt"), b"bbbb", moment)
        .unwrap_or_else(|error| panic!("the file could not be written: {error}"));

    // WHY: the file that differs in its size has a different number of
    //       bytes.
    fs.write_file_at(Path::new("/photos/size.txt"), b"aa", moment)
        .unwrap_or_else(|error| panic!("the file could not be written: {error}"));
    fs.write_file_at(Path::new("/backup/size.txt"), b"aaaa", moment)
        .unwrap_or_else(|error| panic!("the file could not be written: {error}"));

    // WHY: the file that differs in its date has the same bytes and the
    //       same size, but a different time.
    fs.write_file_at(Path::new("/photos/date.txt"), b"same", moment)
        .unwrap_or_else(|error| panic!("the file could not be written: {error}"));
    fs.write_file_at(
        Path::new("/backup/date.txt"),
        b"same",
        UNIX_EPOCH + Duration::from_secs(2_000),
    )
    .unwrap_or_else(|error| panic!("the file could not be written: {error}"));

    // WHY: and the file that is the same on both sides is not reported.
    fs.write_file_at(Path::new("/photos/same.txt"), b"same", moment)
        .unwrap_or_else(|error| panic!("the file could not be written: {error}"));
    fs.write_file_at(Path::new("/backup/same.txt"), b"same", moment)
        .unwrap_or_else(|error| panic!("the file could not be written: {error}"));

    fs
}

/// The entry of the plan with the given name.
fn entry_of<'a>(entries: &'a [SyncPlanEntry], name: &str) -> &'a SyncPlanEntry {
    entries
        .iter()
        .find(|entry| entry.relative_path == Path::new(name))
        .unwrap_or_else(|| panic!("the plan should name {name}: {entries:?}"))
}

#[test]
fn the_comparison_reports_the_three_differences_and_nothing_else() {
    // arrange
    let fs = two_directories();

    // act
    let plan = compare_directories(
        &fs,
        Path::new("/photos"),
        Path::new("/backup"),
        CopyMode::SyncPreview,
        ComparisonDepth::Content,
    )
    .unwrap_or_else(|error| panic!("the comparison should have worked: {error}"));

    // assert
    // WHY: exactly the three files that differ are reported as a
    //       difference. The file that is the same on both sides stands in
    //       the plan with the state "identical", because the
    //       synchronisation has to know that it leaves it alone — but it
    //       is not reported as a difference.
    let differences: Vec<&SyncPlanEntry> = plan
        .entries
        .iter()
        .filter(|entry| entry.state == SyncState::Different)
        .collect();
    assert_eq!(differences.len(), 3, "{:?}", plan.entries);
    let identical = entry_of(&plan.entries, "same.txt");
    assert_eq!(identical.state, SyncState::Identical);
    // WHY: and the names of the three differences are the names of the
    //       files that differ.
    let mut names: Vec<String> = differences
        .iter()
        .map(|entry| entry.relative_path.to_string_lossy().to_string())
        .collect();
    names.sort();
    assert_eq!(names, vec!["content.txt", "date.txt", "size.txt"]);
}

#[test]
fn the_comparison_tells_the_three_kinds_of_difference_apart() {
    // arrange
    let fs = two_directories();

    // act
    let plan = compare_directories(
        &fs,
        Path::new("/photos"),
        Path::new("/backup"),
        CopyMode::SyncPreview,
        ComparisonDepth::Content,
    )
    .unwrap_or_else(|error| panic!("the comparison should have worked: {error}"));

    // assert
    // WHY: the file that differs in its content has the same size and the
    //       same date on both sides, and the comparison read the content.
    let content = entry_of(&plan.entries, "content.txt");
    assert_eq!(content.source_size, content.destination_size);
    assert_eq!(content.source_modified, content.destination_modified);
    assert!(content.checksum.is_some(), "{content:?}");
    assert!(content.destination_checksum.is_some(), "{content:?}");

    // WHY: the file that differs in its size has two different sizes.
    let size = entry_of(&plan.entries, "size.txt");
    assert_ne!(size.source_size, size.destination_size);

    // WHY: the file that differs in its date has two different dates.
    let date = entry_of(&plan.entries, "date.txt");
    assert_eq!(date.source_size, date.destination_size);
    assert_ne!(date.source_modified, date.destination_modified);
}
