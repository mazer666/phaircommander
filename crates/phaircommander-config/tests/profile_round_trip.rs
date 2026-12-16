// SPDX-License-Identifier: AGPL-3.0-or-later
//! A profile survives the trip through an export and an import.
//!
//! WHAT: the test of the round trip (FR-144): a profile is written as a
//!       document, read back in another directory and resolved into the same
//!       interface.
//! WHY: the export is what makes a profile shareable. A round trip that
//!       loses a decision would make the file of a colleague show something
//!       else than the sender saw — and the promise of the specification
//!       (section 7.3) would be void.
//! EXAMPLE: `cargo test -p phaircommander-config --test profile_round_trip`

use std::fs;
use std::path::PathBuf;

use phaircommander_config::InputContext;
use phaircommander_config::profile::{Profile, resolve};

/// The counter that makes the name of a directory unique.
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

/// A profile with every kind of decision in it.
fn complete_profile() -> Profile {
    let source = r#"
name = "complete"
description = "Every kind of decision."

[panels]
show_toolbar = false
show_directory_tree = true
show_quick_view = false
show_job_list = true
show_status_bar = true
show_menu_bar = false
show_command_line = true

[commands]
visibility = "palette"

[display]
hidden = ["panel.copy", "panel.move"]

[display.commands]
"panel.rename" = "visible"

[platform.linux]

[platform.linux.panels]
show_menu_bar = true

[platform.linux.display]
hidden = ["panel.delete"]
"#;

    match Profile::parse(source) {
        Ok(profile) => profile,
        Err(error) => panic!("the profile should be readable: {error}"),
    }
}

#[test]
fn an_exported_profile_comes_back_as_the_same_interface() {
    // arrange
    let profile = complete_profile();
    let before = resolve(InputContext::Keyboard, &profile, "linux");
    let directory = temporary_directory("round-trip");
    let path = directory.join("complete.toml");

    // act
    let document = match profile.to_toml() {
        Ok(document) => document,
        Err(error) => panic!("the profile should be writable: {error}"),
    };
    fs::write(&path, &document)
        .unwrap_or_else(|error| panic!("the profile could not be written: {error}"));
    let imported = match Profile::load(&path) {
        Ok(profile) => profile,
        Err(error) => panic!("the exported profile should be readable: {error}"),
    };
    let after = resolve(InputContext::Keyboard, &imported, "linux");

    // assert
    assert_eq!(before, after);
    // WHY: the export carries the profile and nothing else. A file that
    //       carried a path or a credential would travel with it.
    assert!(!document.contains("/home/"));
    assert!(!document.contains("password"));
    let _ = fs::remove_dir_all(&directory);
}

#[test]
fn the_exported_profile_passes_the_validation_of_the_schema() {
    // arrange
    let profile = complete_profile();
    let directory = temporary_directory("validation");
    let path = directory.join("complete.toml");

    // act
    let document = match profile.to_toml() {
        Ok(document) => document,
        Err(error) => panic!("the profile should be writable: {error}"),
    };
    fs::write(&path, &document)
        .unwrap_or_else(|error| panic!("the profile could not be written: {error}"));
    let imported = Profile::load(&path);

    // assert
    assert!(
        imported.is_ok(),
        "the exported profile should pass the validation: {:?}",
        imported.err()
    );
    let _ = fs::remove_dir_all(&directory);
}

#[test]
fn a_profile_with_an_unknown_key_is_refused() {
    // arrange
    let source = "name = \"broken\"\ndescription = \"Broken.\"\nunknown_key = true\n";

    // act
    let result = Profile::parse(source);

    // assert
    // WHY: a key that the schema does not know would be ignored silently,
    //       and the user would believe that the profile does something that
    //       it does not do.
    assert!(
        result.is_err(),
        "a profile with an unknown key should be refused"
    );
}

#[test]
fn the_shipped_profiles_are_read_by_the_loader() {
    // arrange
    // WHY: the files under config/profiles/ are read by the gate of the
    //       project, but the gate is a script and not the product. The
    //       loader of the product has to read the same files, or the two
    //       shipped profiles are a document that only the gate understands.
    let directory = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../config/profiles");

    // act, assert
    for name in ["clean", "full"] {
        let path = directory.join(format!("{name}.toml"));
        let profile = match Profile::load(&path) {
            Ok(profile) => profile,
            Err(error) => panic!("the profile {name} should be readable: {error}"),
        };
        assert_eq!(profile.name, name);
        assert!(!profile.description.trim().is_empty());
    }
}
