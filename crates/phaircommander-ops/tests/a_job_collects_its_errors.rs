// SPDX-License-Identifier: AGPL-3.0-or-later
//! The acceptance of a job that collects its failures.
//!
//! WHAT: the test copies a tree of ten files of which three fail and
//!       proves that the job carries on and reports the three failures.
//! WHY:  the criterion AC-M1-17 names this test. A job that stops at the
//!       first failure leaves the user with a tree that is half copied and
//!       with no answer to the question of which files are missing (FR-25).
//!       The job therefore processes every entry and collects every failure.
//! EXAMPLE:
//! cargo test -p phaircommander-ops --test a_job_collects_its_errors -- --exact

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use phaircommander_ops::copy::CopyMode;
use phaircommander_ops::fake_fs::FakeFileSystem;
use phaircommander_ops::job::{Job, JobKind, JobState, Priority};
use phaircommander_ops::queue::JobQueue;

/// The number of the files of the tree.
const FILES: usize = 10;

/// Writes the tree and marks three of its files as failing.
fn tree_with_three_failures(fs: &FakeFileSystem) -> Vec<PathBuf> {
    let mut failing = Vec::new();
    for index in 0..FILES {
        let path = PathBuf::from(format!("/photos/file-{index:03}.txt"));
        fs.write_file(&path, format!("payload {index}").as_bytes())
            .unwrap_or_else(|error| panic!("the file could not be written: {error}"));
        if index % 4 == 1 {
            fs.fail_copy_of(&path);
            failing.push(path);
        }
    }
    failing
}

#[test]
fn a_job_processes_every_entry_and_collects_every_failure() {
    // arrange
    let fs = Arc::new(FakeFileSystem::new());
    let failing = tree_with_three_failures(&fs);
    let queue = JobQueue::new(fs.clone(), 1);
    let id = queue.enqueue(Job::new(
        JobKind::Copy {
            source: PathBuf::from("/photos"),
            destination: PathBuf::from("/backup"),
            mode: CopyMode::Verified,
        },
        Priority::Normal,
    ));

    // act
    assert!(queue.wait_until_idle(Duration::from_secs(10)));

    // assert
    let snapshot = queue.snapshot_of(id).expect("the job is known");
    assert_eq!(snapshot.state, JobState::Failed);
    // WHY: the job processed every entry and not only the ones before the
    //       first failure.
    assert_eq!(snapshot.progress.items_done, FILES as u64);
    // WHY: and it collected exactly the three failures.
    assert_eq!(snapshot.errors.len(), 3);
    for error in &snapshot.errors {
        // WHY: every failure names the entry that failed and the reason.
        assert!(!error.item.as_os_str().is_empty(), "{error:?}");
        assert!(!error.message.is_empty(), "{error:?}");
        assert!(
            failing.contains(&error.item),
            "the failure names an unknown entry: {error:?}"
        );
    }
    // WHY: the files that did not fail are in the target.
    for index in 0..FILES {
        let target = PathBuf::from(format!("/backup/file-{index:03}.txt"));
        if failing.contains(&PathBuf::from(format!("/photos/file-{index:03}.txt"))) {
            assert!(!fs.exists(&target), "{target:?} should not be there");
        } else {
            assert!(fs.exists(&target), "{target:?} should be there");
        }
    }
}

#[test]
fn the_failures_of_the_job_are_readable_for_every_job() {
    // arrange
    let fs = Arc::new(FakeFileSystem::new());
    tree_with_three_failures(&fs);
    let queue = JobQueue::new(fs.clone(), 1);
    let id = queue.enqueue(Job::new(
        JobKind::Copy {
            source: PathBuf::from("/photos"),
            destination: PathBuf::from("/backup"),
            mode: CopyMode::Verified,
        },
        Priority::Normal,
    ));
    assert!(queue.wait_until_idle(Duration::from_secs(10)));

    // act
    let errors = queue.errors_of(id).expect("the job is known");

    // assert
    // WHY: the job list reads the failures of a job on its own, and the
    //       two ways have to tell the same story.
    assert_eq!(errors.len(), 3);
    assert!(errors.iter().all(|error| !error.message.is_empty()));
    assert!(fs.exists(Path::new("/photos/file-000.txt")));
}
