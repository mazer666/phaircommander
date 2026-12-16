// SPDX-License-Identifier: AGPL-3.0-or-later
//! An operation writes only into the directory that its command names.
//!
//! WHAT: the test copies a directory into another one and looks at every
//!       directory of the file system afterwards.
//! WHY: FR-16 asks for operations that act on the panel that is active and
//!       for a transfer to the other panel that is always explicit. The
//!       operation therefore has to name its target, and it must not touch
//!       a directory that the command did not name — a copy that decides
//!       its target on its own would write into the wrong panel.
//! EXAMPLE:
//! cargo test -p phaircommander-ops --test operations_target_the_active_panel -- --exact

#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use common::SlowFileSystem;
use phaircommander_ops::copy::CopyMode;
use phaircommander_ops::job::{Job, JobKind, JobState, Priority};
use phaircommander_ops::port::FileSystem;
use phaircommander_ops::queue::JobQueue;

#[test]
fn operations_target_the_active_panel() {
    // arrange
    // WHY: the arrangement has three directories — the panel that is
    //       active, the panel that the command names as its target and a
    //       third one that no command names.
    let fs = Arc::new(SlowFileSystem::new(Duration::from_millis(1)));
    fs.write_file(Path::new("/links/a.txt"), b"a")
        .expect("the file could be written");
    fs.write_file(Path::new("/links/b.txt"), b"b")
        .expect("the file could be written");
    fs.write_file(Path::new("/rechts/c.txt"), b"c")
        .expect("the file could be written");
    fs.write_file(Path::new("/drittes/da.txt"), b"d")
        .expect("the file could be written");
    let queue = JobQueue::new(fs.clone(), 1);

    // act
    // WHY: the command names the target of the copy — there is no other
    //       way to say where a copy goes.
    let id = queue.enqueue(Job::new(
        JobKind::Copy {
            source: Path::new("/links").to_path_buf(),
            destination: Path::new("/rechts").to_path_buf(),
            mode: CopyMode::Quick,
        },
        Priority::Normal,
    ));
    assert!(queue.wait_until_idle(Duration::from_secs(5)));

    // assert
    let snapshot = queue.snapshot_of(id).expect("the job is known");
    assert_eq!(snapshot.state, JobState::Done);
    // The named target holds the copied files.
    assert!(fs.exists(Path::new("/rechts/a.txt")));
    assert!(fs.exists(Path::new("/rechts/b.txt")));
    // The file that was in the target is still there — the copy adds.
    assert!(fs.exists(Path::new("/rechts/c.txt")));
    // The panel of the source keeps its files and gains nothing.
    let eintraege = fs
        .read_dir(Path::new("/links"))
        .expect("the directory could be read");
    assert_eq!(
        eintraege.len(),
        2,
        "the source directory should keep exactly its own files"
    );
    // The directory that no command named keeps exactly its own file.
    let drittes = fs
        .read_dir(Path::new("/drittes"))
        .expect("the directory could be read");
    assert_eq!(
        drittes.len(),
        1,
        "no operation should write into a directory that the command did not name"
    );
    assert_eq!(
        fs.read_file(Path::new("/drittes/da.txt"))
            .expect("the file could be read"),
        b"d".to_vec(),
        "the file of the unnamed directory should be untouched"
    );
}
