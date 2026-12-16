// SPDX-License-Identifier: AGPL-3.0-or-later
//! The thread that draws the interface while a long copy runs.
//!
//! WHAT: the test copies a file of a hundred megabytes and measures the
//!       largest gap between two ticks of the thread that stands in for the
//!       interface.
//! WHY: FR-21 asks for an interface that stays responsive, and NFR-09 asks
//!       for the work of the long operations on a thread of its own. A copy
//!       that ran on the thread of the interface would freeze the window
//!       for as long as it lasts — and the user would think the program had
//!       hung.
//! EXAMPLE:
//! cargo test -p phaircommander-ops --test the_interface_thread_is_not_blocked -- --exact

#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use common::SlowFileSystem;
use phaircommander_ops::copy::CopyMode;
use phaircommander_ops::job::{Job, JobKind, JobState, Priority};
use phaircommander_ops::queue::JobQueue;

/// The size of the file that the copy moves — a hundred megabytes.
const GROESSE: usize = 100 * 1024 * 1024;

/// The longest gap between two ticks that the specification allows.
const HOECHSTE_LUECKE: Duration = Duration::from_millis(50);

#[test]
fn the_interface_thread_is_not_blocked() {
    // arrange
    // WHY: the medium of the test answers slowly, so that the copy lasts
    //       longer than a frame of the interface.
    let fs = Arc::new(SlowFileSystem::new(Duration::from_millis(300)));
    let inhalt = vec![7u8; GROESSE];
    fs.write_file(Path::new("/photos/gross.dat"), &inhalt)
        .expect("the file could be written");
    drop(inhalt);
    let queue = JobQueue::new(fs.clone(), 1);
    let id = queue.enqueue(Job::new(
        JobKind::Copy {
            source: Path::new("/photos").to_path_buf(),
            destination: Path::new("/backup").to_path_buf(),
            mode: CopyMode::Quick,
        },
        Priority::Normal,
    ));

    // act
    // WHY: the thread of the test stands in for the thread that draws the
    //       interface: it reads the state of the job in a steady rhythm and
    //       measures the largest gap between two of its ticks.
    let start = Instant::now();
    let mut letzte = Instant::now();
    let mut groesste_luecke = Duration::ZERO;
    let mut fertig = false;
    while start.elapsed() < Duration::from_secs(30) {
        let jetzt = Instant::now();
        let luecke = jetzt - letzte;
        if luecke > groesste_luecke {
            groesste_luecke = luecke;
        }
        letzte = jetzt;
        let snapshot = queue.snapshot_of(id).expect("the job is known");
        if snapshot.state == JobState::Done || snapshot.state == JobState::Failed {
            fertig = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(1));
    }

    // assert
    assert!(fertig, "the copy should have finished");
    let snapshot = queue.snapshot_of(id).expect("the job is known");
    assert_eq!(
        snapshot.state,
        JobState::Done,
        "the copy should have succeeded: {:?}",
        snapshot.errors
    );
    // WHY: the file of a hundred megabytes has to be there — the copy that
    //       the interface did not feel was a copy of the whole file.
    assert!(fs.exists(Path::new("/backup/gross.dat")));
    assert!(
        groesste_luecke < HOECHSTE_LUECKE,
        "the interface should keep its rhythm while the copy runs: the largest gap was {groesste_luecke:?}"
    );
}
