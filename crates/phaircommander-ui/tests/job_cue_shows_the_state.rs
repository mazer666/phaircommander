// SPDX-License-Identifier: AGPL-3.0-or-later
//! The acceptance of the cue of the job.
//!
//! WHAT: the test builds the row of a running job and reads the five values
//!       that the cue carries.
//! WHY:  the criterion AC-M1-11 names this test. The cue of the job is the
//!       one place where the user sees what the program is doing: the state
//!       of the job, the bytes that are done against the bytes that have to
//!       be done, the number of the items, the rate, the remaining time and
//!       the name of the item the job is working on (FR-22g).
//! EXAMPLE:
//! cargo test -p phaircommander-ui --test job_cue_shows_the_state -- --exact

#![allow(clippy::unwrap_used, clippy::expect_used)]

use phaircommander_ui::jobs::{JobKind, JobState, JobSummary};

/// The row of a running job with every value that the cue carries.
fn running_job() -> JobSummary {
    JobSummary::new(7, JobKind::Copy, JobState::Running, 3, 10)
        .with_bytes(4_194_304, 16_777_216)
        .with_current_item(Some("sunset.jpg".to_string()))
        .with_rate(Some(1_048_576))
        .with_eta(Some(12))
}

#[test]
fn the_cue_carries_the_state_of_the_job() {
    // act
    let summary = running_job();

    // assert
    // WHY: the states of the specification are queued, running, verifying,
    //       waiting, done, failed and cancelled.
    assert_eq!(summary.state(), JobState::Running);
    assert_eq!(JobState::all().len(), 7);
    // WHY: every state carries its own name, so that the cue shows seven
    //       different words and not one word seven times.
    let mut names: Vec<String> = JobState::all()
        .iter()
        .map(|state| format!("{:?}", state.text_key()))
        .collect();
    names.sort();
    names.dedup();
    assert_eq!(names.len(), 7, "{names:?}");
}

#[test]
fn the_cue_carries_the_bytes_against_the_total() {
    // act
    let summary = running_job();

    // assert
    assert_eq!(summary.bytes_done(), 4_194_304);
    assert_eq!(summary.bytes_total(), 16_777_216);
}

#[test]
fn the_cue_carries_the_number_of_the_items() {
    // act
    let summary = running_job();

    // assert
    assert_eq!(summary.items_done(), 3);
    assert_eq!(summary.items_total(), 10);
}

#[test]
fn the_cue_carries_the_rate_and_the_remaining_time() {
    // act
    let summary = running_job();

    // assert
    // WHY: without the rate and the estimate a job that copies ten
    //       gigabytes looks like a job that hangs (FR-24, FR-22g).
    assert_eq!(summary.rate(), Some(1_048_576));
    assert_eq!(summary.eta(), Some(12));
}

#[test]
fn the_cue_carries_the_name_of_the_current_item() {
    // act
    let summary = running_job();

    // assert
    // WHY: the user sees which file the job is at. Without the name the
    //       job runs into the dark.
    assert_eq!(summary.current_item(), Some("sunset.jpg"));
}

#[test]
fn a_job_that_has_not_started_carries_no_rate_and_no_item() {
    // act
    let summary = JobSummary::new(8, JobKind::Copy, JobState::Queued, 0, 0);

    // assert
    // WHY: a job that has not begun has no rate and no current item. The
    //       cue shows nothing instead of a number that would be wrong.
    assert_eq!(summary.rate(), None);
    assert_eq!(summary.eta(), None);
    assert_eq!(summary.current_item(), None);
    assert_eq!(summary.bytes_done(), 0);
}
