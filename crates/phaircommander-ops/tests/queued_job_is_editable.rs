// SPDX-License-Identifier: AGPL-3.0-or-later
//! The acceptance of the editable jobs of the queue.
//!
//! WHAT: the test changes a queued job in the four ways the specification
//!       names and proves that the change reaches the work of the job.
//! WHY:  the criterion AC-M1-13 names this test. A job that was submitted
//!       is not frozen (FR-22i): the user may move it in the queue, send it
//!       to another directory, resolve a conflict in another way and choose
//!       another mode. A change that the queue accepts but that the job
//!       ignores would leave the user with a list that lies.
//! EXAMPLE:
//! cargo test -p phaircommander-ops --test queued_job_is_editable -- --exact

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use phaircommander_ops::copy::CopyMode;
use phaircommander_ops::edit::{ConflictPolicy, Edit, EditError};
use phaircommander_ops::fake_fs::FakeFileSystem;
use phaircommander_ops::job::{Job, JobId, JobKind, JobSnapshot, JobState, Priority};
use phaircommander_ops::queue::JobQueue;

/// Writes a file into the fake file system.
fn write_file(fs: &FakeFileSystem, path: &str, content: &[u8]) {
    fs.write_file(Path::new(path), content)
        .unwrap_or_else(|error| panic!("the file could not be written: {error}"));
}

/// Builds the job that copies the tree of the photographs.
fn copy_job(destination: &str) -> Job {
    Job::new(
        JobKind::Copy {
            source: PathBuf::from("/photos"),
            destination: PathBuf::from(destination),
            mode: CopyMode::Verified,
        },
        Priority::Low,
    )
}

/// The job of a snapshot, so that it can be given to another queue.
fn job_of(snapshot: &JobSnapshot) -> Job {
    Job::new(snapshot.kind.clone(), snapshot.priority)
        .with_rules(snapshot.rules)
        .with_policy(snapshot.policy)
}

#[test]
fn a_queued_job_accepts_the_four_changes_and_the_job_works_with_them() {
    // arrange
    let fs = Arc::new(FakeFileSystem::new());
    write_file(&fs, "/photos/a.txt", b"payload");
    // WHY: both targets hold a file already. The conflict policy decides
    //       what happens to them, and a job that ignores the policy would
    //       leave the file of the user untouched or overwrite it without
    //       being asked.
    write_file(&fs, "/backup/a.txt", b"the old content");
    write_file(&fs, "/other/a.txt", b"the old content");

    // WHY: the queue gets no worker. The job therefore stays in the state
    //       "queued", and the test can change it without racing a worker
    //       that would take it in the same instant.
    let queue = JobQueue::new(fs.clone(), 0);
    let id = queue.enqueue(copy_job("/backup"));

    // act
    queue
        .apply_edit(id, Edit::Priority(Priority::High))
        .unwrap_or_else(|error| panic!("the priority should have been changed: {error}"));
    queue
        .apply_edit(id, Edit::Destination(PathBuf::from("/other")))
        .unwrap_or_else(|error| panic!("the destination should have been changed: {error}"));
    queue
        .apply_edit(id, Edit::ConflictPolicy(ConflictPolicy::Always))
        .unwrap_or_else(|error| panic!("the policy should have been changed: {error}"));
    queue
        .apply_edit(id, Edit::VerificationMode(CopyMode::Quick))
        .unwrap_or_else(|error| panic!("the mode should have been changed: {error}"));

    // assert
    let snapshot = queue
        .snapshot_of(id)
        .unwrap_or_else(|| panic!("the job should be known"));
    assert_eq!(snapshot.state, JobState::Queued);
    assert_eq!(snapshot.priority, Priority::High);
    assert_eq!(snapshot.policy, ConflictPolicy::Always);
    match &snapshot.kind {
        JobKind::Copy {
            destination, mode, ..
        } => {
            assert_eq!(destination, &PathBuf::from("/other"));
            assert_eq!(*mode, CopyMode::Quick);
        }
        other => panic!("the job should still copy: {other:?}"),
    }
    // WHY: every change is written down, so that the user can see what
    //       happened to the job.
    assert_eq!(snapshot.history.len(), 4);
}

#[test]
fn the_change_of_the_priority_moves_the_job_in_the_queue() {
    // arrange
    let fs = Arc::new(FakeFileSystem::new());
    let queue = JobQueue::new(fs.clone(), 0);
    let first = queue.enqueue(copy_job("/backup"));
    let second = queue.enqueue(copy_job("/other"));

    // act
    queue
        .apply_edit(second, Edit::Priority(Priority::High))
        .unwrap_or_else(|error| panic!("the priority should have been changed: {error}"));

    // assert
    // WHY: the list of the jobs shows what happens next, and what happens
    //       next is the job with the highest priority.
    let order: Vec<JobId> = queue
        .snapshot()
        .iter()
        .map(|snapshot| snapshot.id)
        .collect();
    assert_eq!(order, vec![second, first]);
}

#[test]
fn the_changed_job_writes_into_the_new_destination_with_the_new_policy_and_mode() {
    // arrange
    let fs = Arc::new(FakeFileSystem::new());
    write_file(&fs, "/photos/a.txt", b"payload");
    write_file(&fs, "/backup/a.txt", b"the old content");
    write_file(&fs, "/other/a.txt", b"the old content");

    let queue = JobQueue::new(fs.clone(), 0);
    let id = queue.enqueue(copy_job("/backup"));
    queue
        .apply_edit(id, Edit::Destination(PathBuf::from("/other")))
        .unwrap_or_else(|error| panic!("the destination should have been changed: {error}"));
    queue
        .apply_edit(id, Edit::ConflictPolicy(ConflictPolicy::Always))
        .unwrap_or_else(|error| panic!("the policy should have been changed: {error}"));
    queue
        .apply_edit(id, Edit::VerificationMode(CopyMode::Quick))
        .unwrap_or_else(|error| panic!("the mode should have been changed: {error}"));

    // act
    // WHY: the queue without a worker carries out nothing. The changed job
    //       therefore goes into a queue with a worker, and there it shows
    //       whether the changes reach the work.
    let running = JobQueue::new(fs.clone(), 1);
    let running_id = running.enqueue(job_of(&queue.snapshot_of(id).unwrap()));
    assert!(running.wait_until_idle(Duration::from_secs(5)));

    // assert
    let done = running
        .snapshot_of(running_id)
        .unwrap_or_else(|| panic!("the job should be known"));
    assert_eq!(done.state, JobState::Done);
    // WHY: the file lies in the new destination.
    assert_eq!(
        fs.read_file(Path::new("/other/a.txt")).unwrap(),
        b"payload".to_vec()
    );
    // WHY: the old destination was not touched at all.
    assert_eq!(
        fs.read_file(Path::new("/backup/a.txt")).unwrap(),
        b"the old content".to_vec()
    );
    // WHY: the mode "quick" compares no checksums. A job that ignored the
    //       change would have compared them.
    assert_eq!(fs.checksum_calls(), 0);
}

#[test]
fn a_change_that_the_state_of_the_job_forbids_is_refused() {
    // arrange
    let fs = Arc::new(FakeFileSystem::new());
    let queue = JobQueue::new(fs.clone(), 1);
    let id = queue.enqueue(Job::new(
        JobKind::CreateDirectory {
            path: PathBuf::from("/photos"),
        },
        Priority::Normal,
    ));
    assert!(queue.wait_until_idle(Duration::from_secs(5)));

    // act
    let result = queue.apply_edit(id, Edit::Priority(Priority::High));

    // assert
    // WHY: the job is done. A job that has run cannot be moved in the
    //       queue any more.
    assert!(
        matches!(result, Err(EditError::WrongState { .. })),
        "{result:?}"
    );
}

#[test]
fn a_change_to_a_job_that_does_not_exist_is_refused() {
    // arrange
    let fs = Arc::new(FakeFileSystem::new());
    let queue = JobQueue::new(fs, 0);

    // act
    let result = queue.apply_edit(JobId::new(404), Edit::Priority(Priority::High));

    // assert
    assert!(
        matches!(result, Err(EditError::UnknownJob { .. })),
        "{result:?}"
    );
}
