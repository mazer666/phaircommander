// SPDX-License-Identifier: AGPL-3.0-or-later
//! The time of the start-up.
//!
//! WHAT: the test starts the program five times in the warm state and
//!       measures the time from the start of the process until the surface
//!       can be operated.
//! WHY: the criterion AC-M2-29 (NFR-04) wants a program that is usable
//!       within 800 ms. A program that needs a second to show its surface
//!       feels slow, and the number is the only way to argue about it.
//! BOUNDARY: the test measures the process of the headless run. The
//!       window of the program needs a display server, and the machine that
//!       runs the tests has none.
//!
//! EXAMPLE:
//! cargo test -p phaircommander-desktop --test the_start_is_fast -- --exact --nocapture

mod support;

/// The number of the measured runs.
const RUNS: usize = 5;

/// The limit of the start-up time in milliseconds.
const LIMIT_MS: u128 = 800;

#[test]
fn the_start_is_fast() {
    // arrange
    // WHY: the first run fuellt den Cache des Betriebssystems und des
    //       Programms; die Messung beginnt danach, denn die Kriterien
    //       sprechen von den warmen Laeufen.
    let mut warmup = support::Running::start("fast-warmup");
    warmup.wait_for_ready();
    warmup.stop();

    // act
    let mut times = Vec::new();
    for index in 0..RUNS {
        let mut running = support::Running::start(&format!("fast-{index}"));
        let output = running.wait_for_ready();
        let elapsed = running.elapsed_since_the_spawn();
        times.push(elapsed.as_millis());
        assert!(
            output.contains("ready"),
            "the program should announce its surface, but it said: {output}"
        );
        running.stop();
    }

    // assert
    for (index, milliseconds) in times.iter().enumerate() {
        println!("run {index}: {milliseconds} ms");
    }
    for (index, milliseconds) in times.iter().enumerate() {
        assert!(
            *milliseconds < LIMIT_MS,
            "the run {index} needed {milliseconds} ms, and the limit is {LIMIT_MS} ms"
        );
    }
}
