// SPDX-License-Identifier: AGPL-3.0-or-later
//! The acceptance of the retry of the failed items.
//!
//! WHAT: the test lets three of ten files fail, retries the job and proves
//!       that the retry touches the three failed files and nothing else.
//! WHY:  the criterion AC-M2-09 names this test. A user who retries a job
//!       after a failure wants the missing files and not a second copy of
//!       the files that are already there (FR-22k). The retry therefore
//!       runs as a job of its own, limited to the items that failed.
//! EXAMPLE:
//! cargo test -p phaircommander-ops --test failed_items_are_retried_on_their_own -- --exact

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use phaircommander_ops::copy::CopyMode;
use phaircommander_ops::fake_fs::FakeFileSystem;
use phaircommander_ops::job::{Job, JobKind, JobState, Priority};
use phaircommander_ops::port::FileSystem;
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

/// The time stamps of the files of the target.
fn stamps(fs: &FakeFileSystem) -> BTreeMap<PathBuf, SystemTime> {
    let mut map = BTreeMap::new();
    for index in 0..FILES {
        let path = PathBuf::from(format!("/backup/file-{index:03}.txt"));
        if let Ok(info) = fs.metadata(&path) {
            map.insert(path, info.modified.unwrap_or(SystemTime::UNIX_EPOCH));
        }
    }
    map
}

#[test]
fn the_retry_runs_the_failed_items_only() {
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
    assert!(queue.wait_until_idle(Duration::from_secs(10)));
    let failed = queue.snapshot_of(id).expect("the job is known");
    assert_eq!(failed.state, JobState::Failed);
    assert_eq!(failed.failed_items.len(), 3);

    // WHY: the time stamps of the files that were copied are the witness of
    //       the claim that the retry does not touch them.
    let before = stamps(&fs);
    assert_eq!(before.len(), FILES - 3);

    // act
    for path in &failing {
        fs.stop_failing(path);
    }
    let retry = queue
        .apply_edit(id, phaircommander_ops::edit::Edit::RetryFailed)
        .unwrap_or_else(|error| panic!("the retry should have been started: {error}"));
    let retry_id = retry.expect("the retry should be a job of its own");
    assert!(queue.wait_until_idle(Duration::from_secs(10)));

    // assert
    let retried = queue.snapshot_of(retry_id).expect("the job is known");
    assert_eq!(retried.state, JobState::Done);
    // WHY: the retry is limited to the files that failed.
    assert_eq!(retried.progress.items_done, 3);
    // WHY: the three failed files are in the target now.
    for index in 0..FILES {
        let target = PathBuf::from(format!("/backup/file-{index:03}.txt"));
        if failing.contains(&PathBuf::from(format!("/photos/file-{index:03}.txt"))) {
            assert!(fs.exists(&target), "{target:?} should be there");
        }
    }
    // WHY: the seven files that were copied already carry the time stamp
    //       they had before the retry. A retry that copied them again would
    //       give them a new one.
    let after = stamps(&fs);
    assert_eq!(after.len(), FILES);
    for (path, stamp) in &before {
        assert_eq!(
            after.get(path),
            Some(stamp),
            "{path:?} was written a second time"
        );
    }
}
