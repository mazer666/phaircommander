// SPDX-License-Identifier: AGPL-3.0-or-later
//! The profile of the interface is chosen per platform and per context.
//!
//! WHAT: the test of the resolution order of the specification (section
//!       7.3): the built-in default of the active context, then the
//!       profile, then the per-command overrides of that profile, then the
//!       per-platform override.
//! WHY: the promise of the specification is that the user can predict what
//!       the interface shows. A promise that is only written down is not a
//!       promise; this test reads the code that keeps it.
//! EXAMPLE: `cargo test -p phaircommander-config --test profile_per_platform_and_context`

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use phaircommander_config::InputContext;
use phaircommander_config::profile::{
    CommandVisibility, Profile, ProfileCatalog, ProfileSelection, resolve, resolve_selected,
};

/// The counter that makes the name of a temporary directory unique.
static COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// A directory that the test may write into and that it removes again.
fn temporary_directory(label: &str) -> PathBuf {
    let unique = COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let path = std::env::temp_dir().join(format!(
        "phaircommander-profile-{label}-{}-{unique}",
        std::process::id()
    ));
    fs::create_dir_all(&path)
        .unwrap_or_else(|error| panic!("the directory could not be created: {error}"));
    path
}
/// A profile that hides the furniture of the surface.
fn clean_profile() -> Profile {
    let source = r#"
name = "clean"
description = "Only the two panels and the command line."

[panels]
show_toolbar = false
show_directory_tree = false
show_quick_view = false
show_job_list = false
show_status_bar = true
show_menu_bar = false
show_command_line = true

[commands]
visibility = "palette"
"#;

    match Profile::parse(source) {
        Ok(profile) => profile,
        Err(error) => panic!("the profile should be readable: {error}"),
    }
}

/// A profile that hides one command and shows another one again.
fn profile_with_command_overrides() -> Profile {
    let source = r#"
name = "custom"
description = "One command less."

[display]
hidden = ["panel.copy"]

[display.commands]
"panel.move" = "visible"
"#;

    match Profile::parse(source) {
        Ok(profile) => profile,
        Err(error) => panic!("the profile should be readable: {error}"),
    }
}

/// A profile that carries an override for one platform.
fn profile_with_a_platform_override() -> Profile {
    let source = r#"
name = "tv"
description = "The menu bar belongs to the desktop."

[panels]
show_menu_bar = false

[platform.linux]

[platform.linux.panels]
show_menu_bar = true
"#;

    match Profile::parse(source) {
        Ok(profile) => profile,
        Err(error) => panic!("the profile should be readable: {error}"),
    }
}

#[test]
fn the_profile_is_chosen_per_platform_and_per_context() {
    // arrange
    let profile = clean_profile();

    // act
    let keyboard = resolve(InputContext::Keyboard, &profile, "linux");
    let touch = resolve(InputContext::Touch, &profile, "linux");

    // assert
    // WHY: the profile removes the furniture in every context.
    assert!(!keyboard.panels.show_toolbar);
    assert!(!touch.panels.show_toolbar);
    // WHY: the built-in default of the context decides about the areas that
    //       the profile does not name. The profile names every area here,
    //       so the two answers agree about them.
    assert!(keyboard.panels.show_status_bar);
    assert!(touch.panels.show_status_bar);
    // WHY: the choice of one context does not change the choice of another.
    //       The resolution is a pure function, so the second call cannot
    //       change the first answer.
    let keyboard_again = resolve(InputContext::Keyboard, &profile, "linux");
    assert_eq!(keyboard, keyboard_again);
}

#[test]
fn the_built_in_default_of_the_context_comes_first() {
    // arrange
    // WHY: the profile names no area, so the built-in default of the
    //       context decides about all of them.
    let source = "name = \"empty\"\ndescription = \"Nothing.\"\n";
    let profile = match Profile::parse(source) {
        Ok(profile) => profile,
        Err(error) => panic!("the profile should be readable: {error}"),
    };

    // act
    let keyboard = resolve(InputContext::Keyboard, &profile, "linux");
    let touch = resolve(InputContext::Touch, &profile, "linux");

    // assert
    assert!(keyboard.panels.show_menu_bar);
    assert!(!touch.panels.show_menu_bar);
    assert_eq!(touch.commands, CommandVisibility::Palette);
}

#[test]
fn the_per_command_overrides_come_after_the_profile() {
    // arrange
    let profile = profile_with_command_overrides();

    // act
    let interface = resolve(InputContext::Keyboard, &profile, "linux");

    // assert
    // WHY: a command that the profile hides is hidden.
    assert_eq!(
        interface.visibility_of("panel.copy"),
        CommandVisibility::Hidden
    );
    // WHY: a command that the profile shows again is visible.
    assert_eq!(
        interface.visibility_of("panel.move"),
        CommandVisibility::Visible
    );
    // WHY: a command that no layer names keeps the general state.
    assert_eq!(
        interface.visibility_of("panel.rename"),
        CommandVisibility::Visible
    );
}

#[test]
fn the_per_platform_override_comes_last() {
    // arrange
    let profile = profile_with_a_platform_override();

    // act
    let linux = resolve(InputContext::Keyboard, &profile, "linux");
    let android = resolve(InputContext::Keyboard, &profile, "android");

    // assert
    // WHY: the override of the platform is the last step of the order, so
    //       it wins over the profile.
    assert!(linux.panels.show_menu_bar);
    // WHY: a platform without an override keeps the answer of the profile.
    assert!(!android.panels.show_menu_bar);
}

#[test]
fn the_selection_names_the_profile_per_platform_and_per_context() {
    // arrange
    let selection = ProfileSelection {
        default: "full".to_string(),
        per_context: BTreeMap::from([("touch".to_string(), "clean".to_string())]),
        per_platform: BTreeMap::from([("android".to_string(), "clean".to_string())]),
    };

    // act, assert
    // WHY: the context wins over the platform, because the context names
    //       the device in the hand.
    assert_eq!(selection.profile_for("touch", "linux"), "clean");
    assert_eq!(selection.profile_for("keyboard", "android"), "clean");
    // WHY: a case that no table names keeps the default.
    assert_eq!(selection.profile_for("keyboard", "linux"), "full");
}

#[test]
fn a_selection_that_names_a_missing_profile_falls_back_to_the_default() {
    // arrange
    let selection = ProfileSelection {
        default: "full".to_string(),
        ..ProfileSelection::default()
    };
    let profile = match Profile::parse("name = \"clean\"\ndescription = \"Only the panels.\"\n") {
        Ok(profile) => profile,
        Err(error) => panic!("the profile should be readable: {error}"),
    };

    // act
    let interface = resolve_selected(
        &selection,
        std::slice::from_ref(&profile),
        InputContext::Keyboard,
        "linux",
    );

    // assert
    // WHY: a missing profile must not empty the surface. The built-in
    //       default of the context answers instead.
    assert!(interface.panels.show_menu_bar);
    assert!(interface.panels.show_toolbar);
}

#[test]
fn the_catalogue_reads_the_profiles_of_a_directory() {
    // arrange
    let directory = temporary_directory("catalogue");
    let document = "name = \"mine\"\ndescription = \"My profile.\"\n";
    fs::write(directory.join("mine.toml"), document)
        .unwrap_or_else(|error| panic!("the profile could not be written: {error}"));
    fs::write(directory.join("notes.txt"), "not a profile")
        .unwrap_or_else(|error| panic!("the file could not be written: {error}"));

    // act
    let catalog = ProfileCatalog::load_directory(&directory);

    // assert
    // WHY: the catalogue holds the profile and nothing else. A file that
    //       is not a profile is skipped, and a broken profile does not stop
    //       the others.
    assert_eq!(catalog.names(), vec!["mine"]);
    assert!(catalog.get("mine").is_some());
    assert!(catalog.get("full").is_none());
    let _ = fs::remove_dir_all(&directory);
}
