// SPDX-License-Identifier: AGPL-3.0-or-later
//! The headless run of the desktop build.
//!
//! WHAT: the start of the application without a window (`wants_headless`,
//!       `run`). The application builds its surface, draws one frame
//!       without a display server, announces itself with the line
//!       `ready` and waits until the input ends.
//! WHY: the acceptance criteria of the milestones M0 and M2 look at the
//!       running process — how many sockets it opens, whether it asks for
//!       administrator rights, where it writes. A window needs a screen, and
//!       a machine that runs the tests has no screen. The headless run is
//!       therefore the same program without a window: the same composition,
//!       the same configuration, the same rules — and nothing that only
//!       exists for the picture.
//! BOUNDARY: this module starts no window, opens no socket and asks for no
//!       right. It draws one frame and it waits.
//!
//! EXAMPLE:
//! ```no_run
//! use phaircommander_config::Config;
//! use phaircommander_desktop::headless;
//!
//! let arguments = vec!["phaircommander-desktop".to_string(), "--headless".to_string()];
//! assert!(headless::wants_headless(&arguments));
//! // WHY: without a window the program waits for the end of the input.
//! let _ = headless::run(&Config::safe());
//! ```

use std::io::{BufRead, BufReader, Write};

use phaircommander_config::Config;

use crate::composition::{build_desktop_app, theme_visuals};

/// The line that the program prints when the first frame is drawn.
///
/// WHY: the test of the process waits for this line. It is the moment at
///       which the surface is alive and the start-up is over.
pub const READY_LINE: &str = "ready";

/// The word that ends the wait of the headless run.
///
/// WHY: the test of the process writes this word into the input of the
///       program and closes it. Both end the wait, and the program leaves
///       the way it came.
pub const QUIT_WORD: &str = "quit";

/// The prefix of the line that names the directory of the configuration.
///
/// WHY: the test of the writes has to know where the program writes, and
///       the place of the configuration directory depends on the platform.
///       The program says it itself.
pub const CONFIGURATION_PREFIX: &str = "configuration directory:";

/// The width of the surface of the headless frame.
const FRAME_WIDTH: f32 = 1280.0;

/// The height of the surface of the headless frame.
const FRAME_HEIGHT: f32 = 800.0;

/// Whether the program shall run without a window.
///
/// WHY: the argument is the only way to ask for the headless run, because
///       the program has no other way to know that nobody is watching the
///       screen.
///
/// EXAMPLE:
/// ```
///
/// use phaircommander_desktop::headless;
///
/// assert!(headless::wants_headless(&["program".to_string(), "--headless".to_string()]));
/// assert!(!headless::wants_headless(&["program".to_string()]));
/// ```
pub fn wants_headless(arguments: &[String]) -> bool {
    arguments
        .iter()
        .skip(1)
        .any(|argument| argument == "--headless")
}

/// Runs the application without a window.
///
/// WHY: the function builds the same application as the window does, draws
///       one frame with it and then waits. The state of the session is
///       written when the wait is over, exactly as the window writes it
///       when it closes.
///
/// EXAMPLE:
/// ```no_run
/// use phaircommander_config::Config;
/// use phaircommander_desktop::headless;
///
/// if let Err(error) = headless::run(&Config::safe()) {
///     eprintln!("the headless run failed: {error}");
/// }
/// ```
pub fn run(config: &Config) -> Result<(), String> {
    let mut app = build_desktop_app(config);

    // WHY: the directory of the configuration is named before the frame,
    //       because a reader of the output has to know where the program
    //       writes before it looks at what was written.
    if let Some(directory) = crate::composition::configuration_directory() {
        println!("{CONFIGURATION_PREFIX} {}", directory.display());
    }

    // WHY: the frame is drawn with a plain context of egui and not with the
    //       window of eframe. The window needs a display server, and the
    //       context needs nothing but the screen that the frame describes.
    let context = egui::Context::default();
    context.set_visuals(theme_visuals(true));
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::pos2(0.0, 0.0),
            egui::vec2(FRAME_WIDTH, FRAME_HEIGHT),
        )),
        ..Default::default()
    };

    // WHY: the frame is run with the plain context of egui. The method
    //       hands the root area to the drawing, and the surface of the
    //       application draws itself into it.
    let mut output = context.run_ui(input, |ui| {
        app.draw(ui);
    });
    // WHY: the textures of the frame belong to a window that is not there.
    //       The deltas are cleared, because nobody applies them, and a
    //       delta that is dropped without being cleared stops the program.
    output.textures_delta.clear();

    // WHY: the line is printed after the frame and not before it. A reader
    //       of the line knows that the surface was alive.
    println!("{READY_LINE}");
    let _ = std::io::stdout().flush();

    wait_for_the_end();

    // WHY: the state of the session is written when the program ends, and
    //       the headless run is an end like every other end (FR-16).
    app.write_the_session();
    Ok(())
}

/// Waits until the input ends or asks for the end.
///
/// WHY: the wait gives the test the time to look at the process while it
///       lives. The word `quit` ends the wait, and so does the end of the
///       input.
fn wait_for_the_end() {
    let stdin = std::io::stdin();
    let mut lines = BufReader::new(stdin.lock());
    let mut line = String::new();
    loop {
        line.clear();
        match lines.read_line(&mut line) {
            Ok(0) => return,
            Ok(_) => {
                if line.trim().eq_ignore_ascii_case(QUIT_WORD) {
                    return;
                }
            }
            Err(_) => return,
        }
    }
}
