// SPDX-License-Identifier: AGPL-3.0-or-later
//! The acceptance of the progress of a running job.
//!
//! WHAT: the test watches a copy while it runs and reads the progress, the
//!       rate and the estimate of the rest out of the snapshot.
//! WHY:  the criterion AC-M1-16 names this test. A user who does not know
//!       how long a copy will take cannot decide whether to wait or to stop
//!       (FR-24). The cue of the job therefore carries the bytes that are
//!       done, the bytes per second and the seconds that are left — and the
//!       cancellation ends the job without taking the finished work back.
//! EXAMPLE:
//! cargo test -p phaircommander-ops --test job_reports_progress_and_can_be_cancelled -- --exact

#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use common::{SlowFileSystem, wait_for, write_many};
use phaircommander_ops::copy::CopyMode;
use phaircommander_ops::edit::Edit;
use phaircommander_ops::job::{Job, JobKind, JobState, Priority};
use phaircommander_ops::queue::JobQueue;

/// The number of the files of the tree.
///
/// WHY: the rate needs a second of work before it can be said. The tree
///       therefore holds more files than the copy needs for that second.
const FILES: usize = 150;

#[test]
fn a_running_job_reports_the_bytes_the_rate_and_the_estimate() {
    // arrange
    let fs = Arc::new(SlowFileSystem::new(Duration::from_millis(10)));
    write_many(&fs, "/photos", FILES);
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
    // WHY: the test waits for the first bytes, and then for the moment in
    //       which the rate is a number and not a guess.
    let first = wait_for(
        &queue,
        id,
        |snapshot| snapshot.progress.bytes_done > 0,
        Duration::from_secs(10),
    );
    let measured = wait_for(
        &queue,
        id,
        |snapshot| snapshot.progress.bytes_per_second.is_some(),
        Duration::from_secs(10),
    );

    // assert
    assert!(first.progress.bytes_total > 0);
    // WHY: the bytes that are done grow while the copy runs.
    assert!(measured.progress.bytes_done >= first.progress.bytes_done);
    // WHY: as long as the job has not run a second, there is no rate and no
    //       estimate. The cue shows nothing instead of a number that would
    //       be wrong.
    assert_eq!(first.progress.bytes_per_second, None);
    assert_eq!(first.progress.eta_seconds, None);
    // WHY: the rate is a number of bytes per second.
    let rate = measured
        .progress
        .bytes_per_second
        .expect("the rate should be known");
    assert!(rate > 0, "the rate should be positive: {rate}");
    // WHY: and the cue knows how long the rest of the job will take. The
    //       number of seconds may be zero — the rest is then shorter than
    //       a second — but it is a number and not a guess.
    assert!(
        measured.progress.eta_seconds.is_some(),
        "the estimate should be known: {measured:?}"
    );
}

#[test]
fn a_cancel_ends_the_job_and_keeps_what_was_written() {
    // arrange
    let fs = Arc::new(SlowFileSystem::new(Duration::from_millis(10)));
    write_many(&fs, "/photos", FILES);
    let queue = JobQueue::new(fs.clone(), 1);
    let id = queue.enqueue(Job::new(
        JobKind::Copy {
            source: PathBuf::from("/photos"),
            destination: PathBuf::from("/backup"),
            mode: CopyMode::Verified,
        },
        Priority::Normal,
    ));
    wait_for(
        &queue,
        id,
        |snapshot| snapshot.progress.bytes_done > 0,
        Duration::from_secs(10),
    );

    // act
    queue
        .apply_edit(id, Edit::Cancel)
        .unwrap_or_else(|error| panic!("the job should have been cancelled: {error}"));

    // assert
    assert!(queue.wait_until_idle(Duration::from_secs(20)));
    let cancelled = queue.snapshot_of(id).expect("the job is known");
    assert_eq!(cancelled.state, JobState::Cancelled);
    // WHY: the part that was already written stays written.
    assert!(fs.exists(&PathBuf::from("/backup/file-000.txt")));
    assert!(fs.copied() < FILES as u64);
}
