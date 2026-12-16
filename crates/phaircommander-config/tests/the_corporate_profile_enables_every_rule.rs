// SPDX-License-Identifier: AGPL-3.0-or-later
//! The acceptance of the corporate profile.
//!
//! WHAT: the test loads the configuration with the profile \"corporate\" and
//!       with the profile \"standard\" and reads the six switches of
//!       section 9.7.
//! WHY:  the criterion AC-M2-43 names this test. The profile \"corporate\" is
//!       the configuration of a managed machine: every rule of section 9.7
//!       is in force, and the conveniences that cost something are given up
//!       (NFR-30). The profile \"standard\" has to differ from it, otherwise
//!       the one profile would be enough.
//! EXAMPLE:
//! cargo test -p phaircommander-config --test the_corporate_profile_enables_every_rule -- --exact

#![allow(clippy::unwrap_used, clippy::expect_used)]

use phaircommander_config::{SecurityProfile, SecurityRuleId, parse_toml, resolve_security};

/// Reads the rules of the profile with the given name.
fn rules_of(profile: &str) -> phaircommander_config::EffectiveSecurity {
    let source = format!("schema_version = 1\n[security]\nprofile = \"{profile}\"\n");
    let config = parse_toml(&source)
        .unwrap_or_else(|error| panic!("the configuration should have been read: {error}"));
    resolve_security(&config.security)
}

#[test]
fn the_corporate_profile_enables_every_rule() {
    // act
    let rules = rules_of("corporate");

    // assert
    assert_eq!(rules.profile(), SecurityProfile::Corporate);
    // WHY: every rule of section 9.7 is in force.
    assert!(rules.is_enabled(SecurityRuleId::VerifyDirectoryBeforeRefresh));
    assert!(rules.is_enabled(SecurityRuleId::ReadOnlyOnDemand));
    assert!(rules.is_enabled(SecurityRuleId::ChecksumOnCopy));
    assert!(rules.is_enabled(SecurityRuleId::SymlinksAreNeverFollowed));
    // WHY: the guarantee of the background index is in force as well.
    assert!(rules.is_enabled(SecurityRuleId::NoBackgroundIndex));
    // WHY: and the session is not remembered, so that a managed machine
    //       keeps no trace of the application. The rule that nothing is left
    //       behind is therefore in force.
    assert!(rules.is_enabled(SecurityRuleId::LeavesNothingBehind));
}

#[test]
fn the_standard_profile_differs_from_the_corporate_one() {
    // act
    let standard = rules_of("standard");
    let corporate = rules_of("corporate");

    // assert
    // WHY: the two profiles have to differ in at least one switch,
    //       otherwise the profile would be a name and nothing else.
    let differs = standard.rules().iter().any(|rule| {
        corporate
            .rule(rule.id)
            .map(|other| other.state != rule.state)
            .unwrap_or(false)
    });
    assert!(differs, "the profiles are the same");
    // WHY: the switch that differs is the session: the standard profile
    //       remembers it, the corporate one does not.
    assert!(!standard.is_enabled(SecurityRuleId::LeavesNothingBehind));
    assert!(corporate.is_enabled(SecurityRuleId::LeavesNothingBehind));
}

#[test]
fn the_profile_reports_the_switches_of_the_file_that_it_overrules() {
    // arrange
    let source =
        "schema_version = 1\n[security]\nprofile = \"corporate\"\nremember_session = true\n";
    let config = parse_toml(source)
        .unwrap_or_else(|error| panic!("the configuration should have been read: {error}"));

    // act
    let rules = resolve_security(&config.security);

    // assert
    // WHY: the file asks for a session, the profile refuses it, and the log
    //       says so. A profile that overruled a switch without a word
    //       would leave the user in the dark.
    let notices: Vec<&str> = rules
        .notices()
        .iter()
        .map(|notice| notice.field.as_str())
        .collect();
    assert!(
        notices.contains(&"security.remember_session"),
        "{notices:?}"
    );
    // WHY: and the rule of the profile is the one that counts: the
    //       session is not remembered, and nothing is left behind.
    assert!(rules.is_enabled(SecurityRuleId::LeavesNothingBehind));
}
