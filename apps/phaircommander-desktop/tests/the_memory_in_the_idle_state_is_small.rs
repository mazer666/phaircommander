// SPDX-License-Identifier: AGPL-3.0-or-later
//! The memory of the program in the idle state.
//!
//! WHAT: the test starts the program, lets it rest and reads the resident
//!       memory of its process.
//! WHY: the criterion AC-M2-30 (NFR-05) wants a program that needs less
//!       than 120 MB while it waits for the user. A program that eats the
//!       memory of the machine of the user makes every other program
//!       slower.
//! BOUNDARY: the test reads the memory of the process of the headless run.
//!       The window needs a display server, and the machine that runs the
//!       tests has none.
//!
//! EXAMPLE:
//! cargo test -p phaircommander-desktop --test the_memory_in_the_idle_state_is_small -- --exact --nocapture

mod support;

/// The limit of the memory in kilobytes.
const LIMIT_KB: u64 = 120 * 1024;

/// The time the program rests before the memory is read.
const IDLE: std::time::Duration = std::time::Duration::from_secs(3);

#[test]
fn the_memory_in_the_idle_state_is_small() {
    // arrange
    let mut running = support::Running::start("memory");
    running.wait_for_ready();

    // WHY: the memory is read in the idle state and not in the middle of
    //       the start, where the framework noch seinepuffer fuellt.
    std::thread::sleep(IDLE);

    // act
    let memory = support::resident_memory_of(running.pid());

    // assert
    let Some(memory) = memory else {
        eprintln!(
            "the system of this platform cannot be asked for the memory of a process; \
             the measurement is not possible here"
        );
        running.stop();
        return;
    };

    println!("the resident memory of the program: {memory} kB");
    assert!(
        memory < LIMIT_KB,
        "the program needs {memory} kB in the idle state, and the limit is {LIMIT_KB} kB"
    );

    running.stop();
}
