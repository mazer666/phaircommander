// SPDX-License-Identifier: AGPL-3.0-or-later
//! The switches of the user decide what the copy does.
//!
//! WHAT: the test writes a configuration with every switch of the security
//!       section in the state false and in the state true, resolves the rules
//!       of the file and reads the plan that the application builds from them.
//! WHY: NFR-31 (AC-M2-44) — the switch of a rule belongs to the user, and the
//!       rule is in force exactly when the switch says so. The test of the
//!       operations proves that a rule that is off is not executed; this test
//!       proves the other half of the chain, that the switch of the
//!       configuration file arrives in the rule that the copy obeys. A switch
//!       that is read but never applied is the defect that the finding 53 of
//!       the status board named.
//!
//! EXAMPLE:
//! ```text
//! cargo test -p phaircommander-desktop --test the_switches_of_the_user_reach_the_copy -- --exact
//! ```

#![allow(clippy::unwrap_used, clippy::expect_used)]

use phaircommander_config::{Config, SecurityProfile, resolve_security};
use phaircommander_desktop::security::SecurityPlan;

/// The configuration of a user who decides every switch for himself.
fn with_switches(checksum: bool, symlink: bool, read: bool, refresh: bool) -> Config {
    let mut config = Config::default();
    config.security.profile = SecurityProfile::Custom;
    config.security.checksum_on_copy = checksum;
    config.security.follow_symlinks = symlink;
    config.security.read_only_on_demand = read;
    config.security.verify_directory_before_refresh = refresh;
    config
}

/// The plan of the application for a configuration.
fn plan_of(config: &Config) -> SecurityPlan {
    let rules = resolve_security(&config.security);
    SecurityPlan::from_effective(&rules)
}

#[test]
fn the_switch_of_the_checksum_reaches_the_copy() {
    // act — the switch is off and on.
    let aus = plan_of(&with_switches(false, false, true, true));
    let an = plan_of(&with_switches(true, false, true, true));

    // assert — die Regel folgt dem Schalter.
    assert!(!aus.copy_policy().verifies_checksums());
    assert!(an.copy_policy().verifies_checksums());
}

#[test]
fn the_switch_of_the_symbolic_link_reaches_the_copy() {
    // act — the switch is off and on.
    let aus = plan_of(&with_switches(true, false, true, true));
    let an = plan_of(&with_switches(true, true, true, true));

    // assert — die Regel folgt dem Schalter.
    assert!(!aus.copy_policy().follows_symlinks());
    assert!(an.copy_policy().follows_symlinks());
}

#[test]
fn the_switch_of_the_reading_reaches_the_viewer() {
    // act — the switch is off and on.
    let aus = plan_of(&with_switches(true, false, false, true));
    let an = plan_of(&with_switches(true, false, true, true));

    // assert — die Regel folgt dem Schalter.
    assert!(!aus.read_policy().reads_only_on_demand());
    assert!(an.read_policy().reads_only_on_demand());
}

#[test]
fn the_switch_of_the_refresh_reaches_the_listing() {
    // act — the switch is off and on.
    let aus = plan_of(&with_switches(true, false, true, false));
    let an = plan_of(&with_switches(true, false, true, true));

    // assert — die Regel folgt dem Schalter.
    assert!(!aus.refresh_policy().verifies_before_refresh());
    assert!(an.refresh_policy().verifies_before_refresh());
}

#[test]
fn the_profile_ignores_the_switches_of_the_file() {
    // arrange — a file that switches the rules off, but with the profile
    // that decides the rules itself.
    let mut config = with_switches(false, true, false, false);
    config.security.profile = SecurityProfile::Corporate;

    // act — the rules of the profile are resolved.
    let plan = plan_of(&config);

    // assert — every rule of the profile is in force, whatever the file says.
    assert!(plan.copy_policy().verifies_checksums());
    assert!(!plan.copy_policy().follows_symlinks());
    assert!(plan.read_policy().reads_only_on_demand());
    assert!(plan.refresh_policy().verifies_before_refresh());
}
