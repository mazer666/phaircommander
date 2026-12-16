// SPDX-License-Identifier: AGPL-3.0-or-later
//! The acceptance of the configurable security rules.
//!
//! WHAT: the test reads the six switches of section 9.7 out of a
//!       configuration file and reads the rules that they decide.
//! WHY:  the criterion AC-M2-42 names this test. The security rules of the
//!       product are not carved in stone: every one of them has a switch in
//!       the configuration file, and a switch that is off means that the
//!       rule is not carried out (NFR-29).
//! EXAMPLE:
//! cargo test -p phaircommander-config --test the_security_rules_are_configurable -- --exact

#![allow(clippy::unwrap_used, clippy::expect_used)]

use phaircommander_config::{SecurityProfile, SecurityRuleId, parse_toml, resolve_security};

/// Reads a configuration file with the given switches.
fn with_switches(switches: &str) -> phaircommander_config::Config {
    let source = format!("schema_version = 1\n[security]\nprofile = \"custom\"\n{switches}");
    parse_toml(&source)
        .unwrap_or_else(|error| panic!("the configuration should have been read: {error}"))
}

/// The rules that are in force for the given switches.
fn rules_of(switches: &str) -> phaircommander_config::EffectiveSecurity {
    let config = with_switches(switches);
    resolve_security(&config.security)
}

#[test]
fn every_rule_of_the_specification_has_a_switch() {
    // assert
    // WHY: the six switches of section 9.7 are named in the rule itself, so
    //       that the settings surface can put the switch and the rule next
    //       to each other without guessing.
    assert_eq!(
        SecurityRuleId::VerifyDirectoryBeforeRefresh.switch_name(),
        Some("verify_directory_before_refresh")
    );
    assert_eq!(
        SecurityRuleId::ReadOnlyOnDemand.switch_name(),
        Some("read_only_on_demand")
    );
    assert_eq!(
        SecurityRuleId::ChecksumOnCopy.switch_name(),
        Some("checksum_on_copy")
    );
    assert_eq!(
        SecurityRuleId::SymlinksAreNeverFollowed.switch_name(),
        Some("follow_symlinks")
    );
    assert_eq!(
        SecurityRuleId::LeavesNothingBehind.switch_name(),
        Some("remember_session")
    );
    // WHY: the background index is a guarantee. It has a field in the file
    //       so that a file which carries it can be read at all, but the
    //       field decides nothing.
    assert_eq!(SecurityRuleId::NoBackgroundIndex.switch_name(), None);
    assert!(!SecurityRuleId::NoBackgroundIndex.is_switchable());
}

#[test]
fn the_value_of_every_switch_is_read() {
    // act
    let config = with_switches(
        "verify_directory_before_refresh = false\nbackground_index = true\nremember_session = false\nread_only_on_demand = false\nchecksum_on_copy = false\nfollow_symlinks = true\n",
    );

    // assert
    // WHY: the code that carries the rule reads the value of the switch.
    assert!(!config.security.verify_directory_before_refresh);
    assert!(config.security.background_index);
    assert!(!config.security.remember_session);
    assert!(!config.security.read_only_on_demand);
    assert!(!config.security.checksum_on_copy);
    assert!(config.security.follow_symlinks);
}

#[test]
fn a_switch_that_is_off_means_that_the_rule_is_not_carried_out() {
    // act
    let rules = rules_of(
        "verify_directory_before_refresh = false\nread_only_on_demand = false\nchecksum_on_copy = false\nfollow_symlinks = true\nremember_session = true\n",
    );

    // assert
    // WHY: the rule that is switched off is not executed. A switch that the
    //       code reads but does not obey would be a lie in the settings.
    assert!(!rules.is_enabled(SecurityRuleId::VerifyDirectoryBeforeRefresh));
    assert!(!rules.is_enabled(SecurityRuleId::ReadOnlyOnDemand));
    assert!(!rules.is_enabled(SecurityRuleId::ChecksumOnCopy));
    // WHY: the switch names the deviation from the rule, not the rule
    //       itself: a link that is followed is a link that was dereferenced.
    assert!(!rules.is_enabled(SecurityRuleId::SymlinksAreNeverFollowed));
    // WHY: and the session that is remembered leaves something behind.
    assert!(!rules.is_enabled(SecurityRuleId::LeavesNothingBehind));
}

#[test]
fn a_switch_that_is_on_means_that_the_rule_is_carried_out() {
    // act
    let rules = rules_of(
        "verify_directory_before_refresh = true\nread_only_on_demand = true\nchecksum_on_copy = true\nfollow_symlinks = false\nremember_session = false\n",
    );

    // assert
    assert!(rules.is_enabled(SecurityRuleId::VerifyDirectoryBeforeRefresh));
    assert!(rules.is_enabled(SecurityRuleId::ReadOnlyOnDemand));
    assert!(rules.is_enabled(SecurityRuleId::ChecksumOnCopy));
    assert!(rules.is_enabled(SecurityRuleId::SymlinksAreNeverFollowed));
    assert!(rules.is_enabled(SecurityRuleId::LeavesNothingBehind));
    // WHY: the guarantee of the background index does not depend on a
    //       switch at all.
    assert!(rules.is_enabled(SecurityRuleId::NoBackgroundIndex));
}

#[test]
fn the_profile_decides_where_the_state_of_a_rule_comes_from() {
    // act
    let config = with_switches("checksum_on_copy = false\n");

    // assert
    // WHY: in the profile \"custom\" the switch of the file decides. In
    //       the other profiles the profile decides, and the value of the
    //       file is only reported.
    assert_eq!(config.security.profile, SecurityProfile::Custom);
    let rules = resolve_security(&config.security);
    let rule = rules
        .rule(SecurityRuleId::ChecksumOnCopy)
        .expect("the rule should be known");
    assert_eq!(
        rule.source,
        phaircommander_config::SecurityRuleSource::Switch("checksum_on_copy")
    );
}
