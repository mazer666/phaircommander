// SPDX-License-Identifier: AGPL-3.0-or-later
//! The acceptance of the pause and of the cancellation of a running job.
//!
//! WHAT: the test pauses a running job, continues it and cancels it.
//! WHY:  the criterion AC-M1-14 names this test. A job that runs has to be
//!       stoppable, and a change that the user makes while it runs has to
//!       take effect at the boundary between two items — never in the middle
//!       of a file that is being written (FR-22j). A job that ignores the
//!       pause forces the user to wait for the whole copy.
//! EXAMPLE:
//! cargo test -p phaircommander-ops --test running_job_can_be_paused_and_cancelled -- --exact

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
const FILES: usize = 40;

/// Builds the queue and the job that copies the tree.
fn running_queue(fs: Arc<SlowFileSystem>) -> (JobQueue, phaircommander_ops::job::JobId) {
    let queue = JobQueue::new(fs, 1);
    let id = queue.enqueue(Job::new(
        JobKind::Copy {
            source: PathBuf::from("/photos"),
            destination: PathBuf::from("/backup"),
            mode: CopyMode::Verified,
        },
        Priority::Normal,
    ));
    (queue, id)
}

#[test]
fn a_pause_stops_the_job_and_a_resume_continues_it() {
    // arrange
    let fs = Arc::new(SlowFileSystem::new(Duration::from_millis(10)));
    write_many(&fs, "/photos", FILES);
    let (queue, id) = running_queue(fs.clone());

    // act
    // WHY: the test waits until the job has copied something, so that the
    //       pause has something to stop.
    wait_for(
        &queue,
        id,
        |snapshot| snapshot.progress.items_done >= 3,
        Duration::from_secs(10),
    );
    queue
        .apply_edit(id, Edit::Pause)
        .unwrap_or_else(|error| panic!("the job should have been paused: {error}"));
    std::thread::sleep(Duration::from_millis(200));
    let during = fs.copied();
    std::thread::sleep(Duration::from_millis(200));
    let after = fs.copied();

    // assert
    // WHY: the job stands still while it is paused. The file that was being
    //       written at that moment is finished — the pause takes effect at
    //       the boundary between two items and not in the middle of a file.
    assert_eq!(during, after);
    assert!(
        during > 0,
        "the job should have copied something before the pause"
    );

    // act
    queue
        .apply_edit(id, Edit::Resume)
        .unwrap_or_else(|error| panic!("the job should have been continued: {error}"));

    // assert
    assert!(queue.wait_until_idle(Duration::from_secs(20)));
    let done = queue.snapshot_of(id).expect("the job is known");
    assert_eq!(done.state, JobState::Done);
    assert_eq!(done.progress.items_done, FILES as u64);
    // WHY: the job copied everything, and not only the part before the
    //       pause.
    assert_eq!(fs.copied(), FILES as u64);
}

#[test]
fn a_cancel_ends_the_job_and_keeps_what_was_written() {
    // arrange
    let fs = Arc::new(SlowFileSystem::new(Duration::from_millis(10)));
    write_many(&fs, "/photos", FILES);
    let (queue, id) = running_queue(fs.clone());

    // act
    wait_for(
        &queue,
        id,
        |snapshot| snapshot.progress.items_done >= 3,
        Duration::from_secs(10),
    );
    queue
        .apply_edit(id, Edit::Cancel)
        .unwrap_or_else(|error| panic!("the job should have been cancelled: {error}"));

    // assert
    assert!(queue.wait_until_idle(Duration::from_secs(20)));
    let cancelled = queue.snapshot_of(id).expect("the job is known");
    assert_eq!(cancelled.state, JobState::Cancelled);
    // WHY: the part that was written before the cancellation stays written.
    //       A cancellation does not take the finished work back.
    assert!(fs.exists(&PathBuf::from("/backup/file-000.txt")));
    // WHY: and the job stopped before it copied everything.
    assert!(fs.copied() < FILES as u64);
}
