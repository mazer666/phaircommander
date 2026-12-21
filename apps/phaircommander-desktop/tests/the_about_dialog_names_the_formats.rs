// SPDX-License-Identifier: AGPL-3.0-or-later
//! Integration test: the about dialog names the formats that really work.
//!
//! WHAT: the desktop build is composed, the about dialog is opened, and the
//!       names that it shows are compared with the enumerations of the viewer
//!       crate and of the archive crate.
//! WHY: FR-60 (AC-M2-15) asks the about dialog to state the number of the
//!       formats that are actually supported — truthfully. A dialog that
//!       names a format that the application cannot open is a lie that the
//!       user reads, and a format that the dialog does not name is a
//!       capability the user never learns of. The lists of the dialog come
//!       from the enumerations of the crates, and this test proves that the
//!       names are exactly those enumerations and not a list that was
//!       written by hand.
//!
//! EXAMPLE:
//! ```text
//! cargo test -p phaircommander-desktop --test the_about_dialog_names_the_formats -- --exact
//! ```

#![allow(clippy::unwrap_used, clippy::expect_used)]

use phaircommander_archive::formats::ContainerFormat;
use phaircommander_config::Config;
use phaircommander_desktop::composition::build_application;
use phaircommander_viewer::formats::Capability;
use phaircommander_viewer::image::ImageFormat;

/// The dialog of the about of a composed application.
fn open_dialog() -> phaircommander_ui::AboutDialog {
    let mut app = build_application(&Config::default());
    app.open_about_dialog();
    match app.about_dialog() {
        Some(dialog) => dialog.clone(),
        None => panic!("the about dialog should be open"),
    }
}

#[test]
fn the_about_dialog_names_every_kind_of_the_viewer() {
    // arrange
    let dialog = open_dialog();

    // act
    let named = dialog.formats();

    // assert — one line per kind of file, and every kind is named.
    assert_eq!(named.len(), Capability::all().len());
    assert_eq!(dialog.count(), Capability::all().len());
    for capability in Capability::all() {
        assert!(
            named.iter().any(|line| line.starts_with(capability.name())),
            "the about dialog does not name the kind {}",
            capability.name()
        );
    }
}

#[test]
fn the_about_dialog_names_the_picture_formats_and_nothing_more() {
    // arrange
    let dialog = open_dialog();

    // act
    let entry = match dialog
        .formats()
        .iter()
        .find(|line| line.starts_with("Image"))
    {
        Some(entry) => entry.clone(),
        None => panic!("the about dialog should name the pictures"),
    };
    let detail = match entry.split_once(" (") {
        Some((_, detail)) => detail,
        None => panic!("the entry of the pictures should name the formats"),
    };
    let detail = match detail.strip_suffix(')') {
        Some(detail) => detail,
        None => panic!("the entry of the pictures should end with a bracket"),
    };
    let named: Vec<&str> = detail.split(", ").collect();

    // assert — the entry names exactly the picture formats of the viewer.
    let expected: Vec<&str> = ImageFormat::all()
        .iter()
        .map(|format| format.name())
        .collect();
    assert_eq!(named, expected);
}

#[test]
fn the_about_dialog_names_every_container_format_of_the_archive() {
    // arrange
    let dialog = open_dialog();

    // act
    let entry = match dialog
        .formats()
        .iter()
        .find(|line| line.starts_with("Archive"))
    {
        Some(entry) => entry.clone(),
        None => panic!("the about dialog should name the archive"),
    };

    // assert — the entry of the archive names exactly the container formats
    // of the archive crate, with the compressions of the TAR container.
    let expected = phaircommander_archive::formats::container_formats().join(", ");
    assert!(
        entry.contains(&expected),
        "the entry {entry:?} does not name the container formats {expected:?}"
    );
    for format in ContainerFormat::all() {
        assert!(
            entry.contains(format.name()),
            "the entry {entry:?} does not name the container format {}",
            format.name()
        );
    }
}

#[test]
fn the_about_dialog_names_the_version_of_the_program() {
    // arrange
    let dialog = open_dialog();

    // act
    let version = dialog.version();

    // assert
    assert!(!version.is_empty());
    assert_eq!(version, env!("CARGO_PKG_VERSION"));
}
