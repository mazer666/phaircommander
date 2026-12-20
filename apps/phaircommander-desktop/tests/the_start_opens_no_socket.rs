// SPDX-License-Identifier: AGPL-3.0-or-later
//! The sockets of the start-up.
//!
//! WHAT: the proof of the criterion AC-M2-41 — the program opens no socket
//!       while it starts.
//! WHY: the program is a tool of the machine of the user. A connection
//!       that nobody asked for is a door that somebody else may use. The
//!       number of the sockets of the start-up is therefore zero, and the
//!       test counts them.
//! BOUNDARY: the test counts the sockets of the running program and reads
//!       the sources of the desktop build. It opens no socket of its own.
//!
//! EXAMPLE:
//! ```
//! cargo test -p phaircommander-desktop --test the_start_opens_no_socket -- --exact
//! ```

mod support;

/// The words that would mean that the program knows a socket.
const SOCKET_WORDS: [&str; 6] = [
    "TcpListener",
    "TcpStream",
    "UdpSocket",
    "UnixListener",
    "UnixStream",
    "std::net",
];

#[test]
fn the_start_opens_no_socket() {
    // arrange
    let mut running = support::Running::start("no-socket");
    running.wait_for_ready();

    // act
    let sockets = support::network_sockets_of(running.pid());

    // assert
    assert!(
        sockets.is_empty(),
        "the program should open no socket while it starts, but it had: {sockets:?}"
    );

    // WHY: on the platforms that cannot be asked which socket belongs to
    //       which process, the source is the proof. A program that names no
    //       socket in its own code cannot open one.
    for (path, text) in support::sources_of_the_desktop_build() {
        for word in SOCKET_WORDS {
            assert!(
                !text.contains(word),
                "the source {} names {word} and could therefore open a socket",
                path.display()
            );
        }
    }

    if !support::sockets_are_observable() {
        eprintln!(
            "the sockets of a process cannot be observed on this platform; \
             the proof of the sources was used instead"
        );
    }

    running.stop();
}
