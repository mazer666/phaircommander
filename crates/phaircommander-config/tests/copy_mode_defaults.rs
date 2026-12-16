// SPDX-License-Identifier: AGPL-3.0-or-later
//! The acceptance of the default modes of the copy and of the synchronisation.
//!
//! WHAT: the test reads a configuration file that names no mode at all and
//!       reads the two modes that are in force.
//! WHY:  the criterion AC-M1-09 names this test. A copy that verifies its
//!       checksums and a synchronisation that moves no data are the two
//!       defaults of the product: the destructive case always needs an
//!       explicit act of the user (FR-22b).
//! EXAMPLE:
//! cargo test -p phaircommander-config --test copy_mode_defaults -- --exact

#![allow(clippy::unwrap_used, clippy::expect_used)]

use phaircommander_config::{CopyMode, SyncMode, parse_toml};

/// Reads a configuration file that names no mode at all.
fn without_modes() -> phaircommander_config::Config {
    parse_toml("schema_version = 1\n")
        .unwrap_or_else(|error| panic!("the configuration should have been read: {error}"))
}

#[test]
fn a_copy_without_a_mode_runs_in_the_mode_verified() {
    // act
    let config = without_modes();

    // assert
    // WHY: the verified mode compares the checksums of the source and of the
    //       target. A copy that verifies nothing would leave a damage in the
    //       target unnoticed.
    assert_eq!(config.copy.mode, CopyMode::Verified);
}

#[test]
fn a_synchronisation_without_a_mode_runs_in_the_mode_sync_preview() {
    // act
    let config = without_modes();

    // assert
    // WHY: the preview moves no data at all. A synchronisation that moves
    //       data before the user has seen the plan is one that the user
    //       cannot stop.
    assert_eq!(config.copy.sync_mode, SyncMode::SyncPreview);
}

#[test]
fn the_file_that_names_the_modes_is_obeyed() {
    // arrange
    let source = "schema_version = 1\n[copy]\nmode = \"atomic\"\nsync_mode = \"sync-mirror\"\n";

    // act
    let config = parse_toml(source)
        .unwrap_or_else(|error| panic!("the configuration should have been read: {error}"));

    // assert
    assert_eq!(config.copy.mode, CopyMode::Atomic);
    assert_eq!(config.copy.sync_mode, SyncMode::SyncMirror);
}

#[test]
fn the_shipped_file_names_the_same_defaults() {
    // arrange
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../config/defaults.toml");

    // act
    let config = phaircommander_config::load_file(path)
        .unwrap_or_else(|error| panic!("the shipped file should have been read: {error}"));

    // assert
    // WHY: the file that the product ships and the default of the code have
    //       to be the same. A file that names another mode would change the
    //       behaviour of every new installation.
    assert_eq!(config.copy.mode, CopyMode::Verified);
    assert_eq!(config.copy.sync_mode, SyncMode::SyncPreview);
}
