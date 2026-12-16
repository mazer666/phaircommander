// SPDX-License-Identifier: AGPL-3.0-or-later
//! The acceptance of the basic operations.
//!
//! WHAT: the test copies a file, moves a file, renames a file, deletes a
//!       file and creates a directory, and it reads what the file system
//!       holds afterwards.
//! WHY:  the criterion AC-M1-05 names this test. The five commands of the
//!       product have to reach the file system: a target that exists with
//!       the expected content, a source that is gone after a move, an old
//!       name that is gone after a rename, a deleted file in the trash and
//!       a directory that was created (FR-20). The test runs the jobs
//!       through the queue, because the queue is the way the application
//!       runs a job.
//! EXAMPLE:
//! cargo test -p phaircommander-ops --test basic_operations -- --exact

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use phaircommander_ops::copy::CopyMode;
use phaircommander_ops::fake_fs::FakeFileSystem;
use phaircommander_ops::job::{Job, JobKind, JobState, Priority};
use phaircommander_ops::port::FileSystem;
use phaircommander_ops::queue::JobQueue;

/// Runs the job and waits until it is finished.
fn run(fs: &Arc<FakeFileSystem>, job: Job) -> JobState {
    let file_system: Arc<dyn FileSystem> = fs.clone();
    let queue = JobQueue::new(file_system, 1);
    let id = queue.enqueue(job);
    assert!(
        queue.wait_until_idle(Duration::from_secs(10)),
        "the job should have finished"
    );
    queue
        .snapshot_of(id)
        .expect("the job should be known")
        .state
}

#[test]
fn a_copy_writes_the_target_with_the_content_of_the_source() {
    // arrange
    let fs = Arc::new(FakeFileSystem::new());
    fs.write_file(Path::new("/photos/a.txt"), b"payload")
        .unwrap_or_else(|error| panic!("the file could not be written: {error}"));

    // act
    // WHY: the application builds the job on the directory of the panel and
    //       limits it to the selection. The job therefore copies the tree and
    //       touches the one file of the selection.
    let state = run(
        &fs,
        Job::new(
            JobKind::Copy {
                source: PathBuf::from("/photos"),
                destination: PathBuf::from("/backup"),
                mode: CopyMode::Verified,
            },
            Priority::Normal,
        )
        .with_restricted_items(vec![PathBuf::from("/photos/a.txt")]),
    );

    // assert
    assert_eq!(state, JobState::Done);
    assert_eq!(
        fs.read_file(Path::new("/backup/a.txt")).unwrap(),
        b"payload".to_vec()
    );
    // WHY: the source is still there. A copy does not move.
    assert!(fs.exists(Path::new("/photos/a.txt")));
}

#[test]
fn a_move_leaves_the_source_in_the_trash() {
    // arrange
    let fs = Arc::new(FakeFileSystem::new());
    fs.write_file(Path::new("/photos/a.txt"), b"payload")
        .unwrap_or_else(|error| panic!("the file could not be written: {error}"));

    // act
    let state = run(
        &fs,
        Job::new(
            JobKind::Move {
                source: PathBuf::from("/photos"),
                destination: PathBuf::from("/backup"),
                mode: CopyMode::Verified,
            },
            Priority::Normal,
        )
        .with_restricted_items(vec![PathBuf::from("/photos/a.txt")]),
    );

    // assert
    assert_eq!(state, JobState::Done);
    // WHY: the source is gone.
    assert!(!fs.exists(Path::new("/photos/a.txt")));
    assert_eq!(
        fs.read_file(Path::new("/backup/a.txt")).unwrap(),
        b"payload".to_vec()
    );
    // WHY: and it is in the trash, so that the user can undo the move.
    assert_eq!(fs.trashed(), vec![PathBuf::from("/photos/a.txt")]);
}

#[test]
fn a_rename_leaves_the_old_name_behind() {
    // arrange
    let fs = Arc::new(FakeFileSystem::new());
    fs.write_file(Path::new("/photos/a.txt"), b"payload")
        .unwrap_or_else(|error| panic!("the file could not be written: {error}"));

    // act
    let state = run(
        &fs,
        Job::new(
            JobKind::Rename {
                source: PathBuf::from("/photos/a.txt"),
                destination: PathBuf::from("/photos/b.txt"),
            },
            Priority::Normal,
        ),
    );

    // assert
    assert_eq!(state, JobState::Done);
    assert!(!fs.exists(Path::new("/photos/a.txt")));
    assert!(fs.exists(Path::new("/photos/b.txt")));
}

#[test]
fn a_deletion_puts_the_file_into_the_trash() {
    // arrange
    let fs = Arc::new(FakeFileSystem::new());
    fs.write_file(Path::new("/photos/a.txt"), b"payload")
        .unwrap_or_else(|error| panic!("the file could not be written: {error}"));

    // act
    let state = run(
        &fs,
        Job::new(
            JobKind::Delete {
                paths: vec![PathBuf::from("/photos/a.txt")],
            },
            Priority::Normal,
        ),
    );

    // assert
    assert_eq!(state, JobState::Done);
    // WHY: the file is in the trash and not gone. A deletion that destroys
    //       the data is a deletion the user cannot take back (FR-27).
    assert_eq!(fs.trashed(), vec![PathBuf::from("/photos/a.txt")]);
    assert!(!fs.exists(Path::new("/photos/a.txt")));
}

#[test]
fn a_created_directory_exists_afterwards() {
    // arrange
    let fs = Arc::new(FakeFileSystem::new());

    // act
    let state = run(
        &fs,
        Job::new(
            JobKind::CreateDirectory {
                path: PathBuf::from("/photos"),
            },
            Priority::Normal,
        ),
    );

    // assert
    assert_eq!(state, JobState::Done);
    assert!(fs.exists(Path::new("/photos")));
}
