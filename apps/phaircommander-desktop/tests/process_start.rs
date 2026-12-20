// SPDX-License-Identifier: AGPL-3.0-or-later
//! The start of the program without a screen.
//!
//! WHAT: the proof of the criterion AC-M0-02 — the program starts, reaches
//!       its surface and waits, without asking for an account, a login or a
//!       licence.
//! WHY: the criterion wants a process that can be observed. A window needs
//!       a display server, and the machine that runs the tests has none.
//!       The program therefore starts in its headless run, draws one frame
//!       and says that it is ready.
//! BOUNDARY: the test starts the desktop build and nothing else. It does
//!       not look at the surface itself — that is what the criterion of the
//!       surface is for.
//!
//! EXAMPLE:
//! ```
//! cargo test -p phaircommander-desktop --test process_start -- --exact
//! ```

mod support;

/// The words that would mean that the program asks for something.
const QUESTIONS: [&str; 10] = [
    "password",
    "passphrase",
    "account",
    "login",
    "licence",
    "license",
    "username",
    "sign in",
    "sudo",
    "pkexec",
];

#[test]
fn the_program_reaches_its_surface_without_asking_for_anything() {
    // arrange
    let mut running = support::Running::start("process-start");

    // act
    let start = running.wait_for_ready();

    // assert
    assert!(
        start.contains("ready"),
        "the program should announce its surface, but it said: {start}"
    );

    // WHY: the program waits for the user, and it is still alive while the
    //       test looks at it.
    assert!(
        running.is_alive(),
        "the program should wait for the user of the surface"
    );

    let status = running.stop();
    assert!(
        status.success(),
        "the program should end without an error, but it ended with {status}"
    );

    // WHY: the whole output belongs to the test, and not only the part up
    //       to the line that announces the surface.
    let output = running.output();
    let lower = output.to_lowercase();
    for question in QUESTIONS {
        assert!(
            !lower.contains(question),
            "the program should not ask for {question}, but it said: {output}"
        );
    }
}
