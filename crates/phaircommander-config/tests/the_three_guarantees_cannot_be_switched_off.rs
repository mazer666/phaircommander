// SPDX-License-Identifier: AGPL-3.0-or-later
//! The acceptance of the three guarantees that no switch can break.
//!
//! WHAT: the test writes a configuration file that tries to switch the three
//!       guarantees off and reads what the loader makes of it.
//! WHY:  the criterion AC-M2-45 names this test. Three promises of the
//!       product are not settings: the application sends no telemetry, it
//!       never asks for administrator rights, and it keeps no index. A file
//!       that tries to break them changes nothing, and the log says that
//!       (NFR-32).
//! EXAMPLE:
//! cargo test -p phaircommander-config --test the_three_guarantees_cannot_be_switched_off -- --exact

#![allow(clippy::unwrap_used, clippy::expect_used)]

use phaircommander_config::{SecurityRuleId, parse_toml, resolve_security};

/// The file that tries to break the three guarantees.
fn the_file_that_tries() -> String {
    "schema_version = 1\n[security]\nprofile = \"custom\"\ntelemetry = true\nelevation = true\nbackground_index = true\n".to_string()
}

#[test]
fn the_attempt_to_break_the_guarantees_has_no_effect() {
    // arrange
    let config = parse_toml(&the_file_that_tries())
        .unwrap_or_else(|error| panic!("the configuration should have been read: {error}"));

    // act
    let rules = resolve_security(&config.security);

    // assert
    // WHY: the three values keep their state. The application sends
    //       nothing, asks for no rights and keeps no index.
    assert!(!rules.sends_telemetry());
    assert!(!rules.requests_elevation());
    assert!(!rules.keeps_background_index());
    assert!(rules.is_enabled(SecurityRuleId::NoTelemetry));
    assert!(rules.is_enabled(SecurityRuleId::NoElevation));
    assert!(rules.is_enabled(SecurityRuleId::NoBackgroundIndex));
}

#[test]
fn the_loader_writes_a_message_for_every_attempt() {
    // arrange
    let config = parse_toml(&the_file_that_tries())
        .unwrap_or_else(|error| panic!("the configuration should have been read: {error}"));

    // act
    let rules = resolve_security(&config.security);

    // assert
    // WHY: the log carries a message for every attempt, so that the user
    //       sees that the file was read and that its value had no effect.
    let fields: Vec<&str> = rules
        .notices()
        .iter()
        .map(|notice| notice.field.as_str())
        .collect();
    assert!(fields.contains(&"security.telemetry"), "{fields:?}");
    assert!(fields.contains(&"security.elevation"), "{fields:?}");
    assert!(fields.contains(&"security.background_index"), "{fields:?}");
    for notice in rules.notices() {
        assert!(!notice.message.is_empty(), "{notice:?}");
    }
}

#[test]
fn the_guarantees_hold_in_the_profile_that_follows_the_file() {
    // arrange
    // WHY: the profile \"custom\" follows the file. A guarantee that the
    //       file could break would be no guarantee at all.
    let config = parse_toml(&the_file_that_tries())
        .unwrap_or_else(|error| panic!("the configuration should have been read: {error}"));

    // act
    let rules = resolve_security(&config.security);

    // assert
    assert!(!rules.sends_telemetry());
    assert!(!rules.requests_elevation());
    assert!(!rules.keeps_background_index());
}
