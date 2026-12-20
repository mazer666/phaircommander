// SPDX-License-Identifier: AGPL-3.0-or-later
//! The process and the administrator rights.
//!
//! WHAT: the proof of the criterion AC-M2-39 — the program runs as the user
//!       who started it and never asks for administrator rights.
//! WHY: a program that asks for rights it does not need is a program that
//!       takes the machine of the user. The program has to run under the
//!       same user as the test, and it has to ask for nothing.
//! BOUNDARY: the test looks at the user of the running program and at
//!       what the program says. It asks for no right of its own.
//!
//! EXAMPLE:
//! ```
//! cargo test -p phaircommander-desktop --test the_process_never_asks_for_elevation -- --exact
//! ```

mod support;

/// The words that would mean that the program asks for rights.
///
/// WHY: the rules of the security section name the right that the program
///       does not ask for — "no elevation", "never asks for administrator
///       rights". Those words belong to the description of the rule, and
///       they are no request. A request looks like a command of the system
///       that asks for more rights than the user has.
const ELEVATION_WORDS: [&str; 6] = [
    "sudo",
    "pkexec",
    "runas",
    "do shell script",
    "administrator privileges",
    "root privileges",
];

#[test]
fn the_process_never_asks_for_elevation() {
    // arrange
    let mut running = support::Running::start("elevation");

    // act
    running.wait_for_ready();

    // WHY: the user of the process is the user of the test. A program that
    //       had asked for rights would run under another user. The number
    //       has to be read while the program lives.
    let user = support::effective_user_of(running.pid());
    let own_user = support::effective_user_of(std::process::id());

    let status = running.stop();
    assert!(
        status.success(),
        "the program should end without an error, but it ended with {status}"
    );

    // WHY: the whole output belongs to the test, and not only the part up
    //       to the line that announces the surface. A request that the
    //       program sends later is a request as well.
    let output = running.output();
    let lower = output.to_lowercase();
    for word in ELEVATION_WORDS {
        assert!(
            !lower.contains(word),
            "the program should not ask for {word}, but it said: {output}"
        );
    }

    if let Some(user) = user {
        assert_eq!(
            Some(user),
            own_user,
            "the program should run under the user of the test"
        );
    }

    // WHY: the owner of the file that the program has written says the same
    //       thing as the number of the user of the process. It is the proof
    //       on the platforms that cannot be asked about a running process.
    #[cfg(unix)]
    {
        let probe = running.root.join("probe.txt");
        std::fs::write(&probe, "probe").unwrap_or_else(|error| {
            panic!("the file of the probe should be written: {error}");
        });
        let own = support::owner_of(&probe);
        let written = running.files_written_by_the_program();
        for file in written {
            let owner = support::owner_of(&file);
            assert_eq!(
                own,
                owner,
                "the file {} should belong to the user of the test",
                file.display()
            );
        }
    }
}
