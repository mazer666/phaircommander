// SPDX-License-Identifier: AGPL-3.0-or-later
//! No operation of the queue blocks the thread that draws the interface.
//!
//! WHAT: the test runs an operation that needs more than two hundred
//!       milliseconds and measures the largest gap between two ticks of the
//!       thread that stands in for the interface.
//! WHY: NFR-09 asks for the work of the long operations on a thread of its
//!       own. An operation that ran on the thread of the interface would
//!       stop the drawing for as long as it lasts, and the user would see a
//!       program that hangs.
//! EXAMPLE:
//! cargo test -p phaircommander-ops --test no_operation_blocks_the_interface -- --exact

#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use common::{SlowFileSystem, write_many};
use phaircommander_ops::copy::CopyMode;
use phaircommander_ops::job::{Job, JobKind, JobState, Priority};
use phaircommander_ops::queue::JobQueue;

/// The number of the files that the operation moves.
const DATEIEN: usize = 100;

/// The time the operation has to take.
const DAUER: Duration = Duration::from_millis(200);

/// The longest gap between two ticks that the specification allows.
const HOECHSTE_LUECKE: Duration = Duration::from_millis(50);

#[test]
fn no_operation_blocks_the_interface() {
    // arrange
    let fs = Arc::new(SlowFileSystem::new(Duration::from_millis(3)));
    write_many(&fs, "/photos", DATEIEN);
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
    let dauer = start.elapsed();

    // assert
    assert!(fertig, "the operation should have finished");
    assert!(
        dauer >= DAUER,
        "the operation should have taken its time: {dauer:?}"
    );
    assert!(
        groesste_luecke < HOECHSTE_LUECKE,
        "the interface should keep its rhythm while the operation runs: the largest gap was {groesste_luecke:?}"
    );
}
