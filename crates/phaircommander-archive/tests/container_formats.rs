// SPDX-License-Identifier: AGPL-3.0-or-later
//! Integration test: the list of the container formats of the crate.
//!
//! WHAT: the function `container_formats` is called and compared with the
//!       enumerations of the container formats and of the compressions.
//! WHY: the about dialog of the application names the formats that the
//!       archive crate opens (FR-60), and the list comes from the
//!       enumerations of the crate. A format that the crate supports and
//!       that the list does not name would be a format that the user never
//!       learns of.
//!
//! EXAMPLE:
//! ```text
//! cargo test -p phaircommander-archive --test container_formats -- --exact
//! ```

#![allow(clippy::unwrap_used, clippy::expect_used)]

use phaircommander_archive::formats::{ContainerFormat, TarCompression, container_formats};

#[test]
fn the_list_names_every_container_format() {
    // act
    let named = container_formats();

    // assert
    assert_eq!(named.len(), ContainerFormat::all().len());
    for format in ContainerFormat::all() {
        assert!(
            named.iter().any(|line| line.starts_with(format.name())),
            "the list does not name the container format {}",
            format.name()
        );
    }
}

#[test]
fn the_entry_of_the_tar_names_every_compression() {
    // act
    let named = container_formats();
    let entry = match named.iter().find(|line| line.starts_with("TAR")) {
        Some(entry) => entry.clone(),
        None => panic!("the list should name the TAR container"),
    };

    // assert
    for compression in TarCompression::all() {
        assert!(
            entry.contains(compression.name()),
            "the entry {entry:?} does not name the compression {}",
            compression.name()
        );
    }
}
