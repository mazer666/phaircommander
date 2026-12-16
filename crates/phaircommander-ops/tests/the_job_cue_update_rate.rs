// SPDX-License-Identifier: AGPL-3.0-or-later
//! The rate of the updates of the cue of the job.
//!
//! WHAT: the test copies two hundred files and counts the reports that the
//!       queue passes on to the interface.
//! WHY: NFR-09b asks for at most ten updates per second. A copy that reports
//!       every file would flood the interface, and the interface would spend
//!       its time on the reports instead of on the drawing. The test counts
//!       the reports at the place where they arrive — in the state of the
//!       job — and it looks at the reports that were dropped as well.
//! EXAMPLE:
//! cargo test -p phaircommander-ops --test the_job_cue_update_rate -- --exact

#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use common::{SlowFileSystem, write_many};
use phaircommander_ops::copy::CopyMode;
use phaircommander_ops::job::{Job, JobKind, JobState, Priority};
use phaircommander_ops::queue::JobQueue;

/// The number of the files that the copy moves.
const DATEIEN: usize = 200;

/// The time the copy has to run, so that the rate can be measured.
const DAUER: Duration = Duration::from_millis(1000);

/// The greatest number of the updates per second that the specification allows.
const HOECHSTE_RATE: f64 = 10.0;

#[test]
fn the_job_cue_update_rate() {
    // arrange
    // WHY: the copy has to run for about a second, otherwise the rate
    //       cannot be measured at all.
    let fs = Arc::new(SlowFileSystem::new(Duration::from_millis(5)));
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
    // WHY: the interface reads the state of the job, and the state counts
    //       the reports that the queue passed on and the ones it dropped.
    let start = Instant::now();
    let mut updates = 0;
    let mut dropped = 0;
    while !queue.wait_until_idle(Duration::from_millis(20)) {
        let snapshot = queue.snapshot_of(id).expect("the job is known");
        updates = snapshot.updates;
        dropped = snapshot.dropped_updates;
    }
    let dauer = start.elapsed();
    let snapshot = queue.snapshot_of(id).expect("the job is known");

    // assert
    assert!(
        dauer >= DAUER,
        "the copy should have run for about a second: {dauer:?}"
    );
    let erlaubt = (HOECHSTE_RATE * dauer.as_secs_f64()) as u64 + 1;
    assert!(
        updates <= erlaubt,
        "the cue should not update more than ten times per second: {updates} updates in {dauer:?}"
    );
    assert!(
        dropped > 0,
        "the reports that exceed the rate should be dropped"
    );
    // WHY: the limit may not cost the state of the job — the copy is done
    //       and every file is moved.
    assert_eq!(snapshot.state, JobState::Done);
    assert_eq!(snapshot.progress.items_done, DATEIEN as u64);
}
