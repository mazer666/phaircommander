// SPDX-License-Identifier: AGPL-3.0-or-later
//! The writes of the program.
//!
//! WHAT: the proof of the criterion AC-M2-40 — every file that the program
//!       writes lies inside its directory of the configuration.
//! WHY: a program that leaves something behind on a machine that is not its
//!       own is a program that says something about the files of the user.
//!       The rule of the specification is that the program leaves nothing
//!       behind outside of its own directory.
//! BOUNDARY: the test redirects every directory that the program may write
//!       into and counts the files that appear there. It does not watch the
//!       whole machine.
//!
//! EXAMPLE:
//! ```
//! cargo test -p phaircommander-desktop --test every_write_is_inside_the_configuration_directory -- --exact
//! ```

mod support;

#[test]
fn every_write_is_inside_the_configuration_directory() {
    // arrange
    let mut running = support::Running::start("writes");

    // act
    let output = running.wait_for_ready();
    let configuration_directory = support::configuration_directory_of_the_output(&output)
        .unwrap_or_else(|| {
            panic!("the program should name its directory of the configuration: {output}")
        });
    let status = running.stop();
    assert!(
        status.success(),
        "the program should end without an error, but it ended with {status}"
    );

    // assert
    let files = running.files_written_by_the_program();
    for file in &files {
        println!("the program has written {}", file.display());
    }

    for file in &files {
        assert!(
            file.starts_with(&configuration_directory),
            "the file {} lies outside the directory of the configuration {}",
            file.display(),
            configuration_directory.display()
        );
    }

    // WHY: the directory of the configuration has to lie below the
    //       directories that the test has redirected. Only then can the
    //       test see every file of the program. On Windows the directory
    //       of the configuration cannot be redirected, and the test says
    //       so instead of pretending that it has seen everything.
    if configuration_directory.starts_with(&running.root) {
        assert!(
            files.iter().any(|file| file.ends_with("session.toml")),
            "the program should have written the state of the session into {}",
            configuration_directory.display()
        );
    } else {
        eprintln!(
            "the directory of the configuration {} lies outside the directories \
             of the test; the writes of the program cannot be counted here",
            configuration_directory.display()
        );
    }
}
