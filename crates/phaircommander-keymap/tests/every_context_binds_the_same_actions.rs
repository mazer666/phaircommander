// SPDX-License-Identifier: AGPL-3.0-or-later
//! Every context binds the same actions.
//!
//! WHAT: the test reads the catalogue of the configuration and compares the
//!       actions of the five contexts with one another.
//! WHY: FR-101 asks that the key binding, the pointer, the touch gesture, the
//!       D-pad and the controller reach the same actions. A context that binds
//!       fewer actions than another is a context in which a command cannot be
//!       carried out at all — and the difference is invisible until a user
//!       reaches for a command that the context does not know.
//! EXAMPLE:
//! cargo test -p phaircommander-keymap --test every_context_binds_the_same_actions -- --exact

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use phaircommander_keymap::{Context, Keymap};

/// The bindings that two actions of one context share on purpose.
///
/// WHY: the same key carries different commands on different surfaces — F3
///       opens the viewer in the panel, searches forward in the viewer and
///       jumps to the next conflict in the rename dialog; the double click
///       opens the file in the panel and closes the viewer in the viewer. The
///       surface with the focus decides, and the binding table alone cannot
///       know it. The reference describes the rule in docs/KEYMAP.md.
const GEMEINSAM: [&str; 3] = ["F3", "Shift+F3", "double-click"];

/// The file of the catalogue of the bindings.
fn catalogue_file() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../config/keymap.toml")
}

/// The tables of the contexts, as the configuration file writes them.
fn tables() -> BTreeMap<Context, BTreeMap<String, String>> {
    let text = std::fs::read_to_string(catalogue_file())
        .unwrap_or_else(|error| panic!("the catalogue could not be read: {error}"));
    let wert: toml::Value = toml::from_str(&text)
        .unwrap_or_else(|error| panic!("the catalogue could not be read: {error}"));
    let input = wert
        .get("input")
        .unwrap_or_else(|| panic!("the catalogue has no section [input]"));

    let mut tabellen = BTreeMap::new();
    for context in Context::all() {
        let abschnitt = input
            .get(context.config_name())
            .unwrap_or_else(|| panic!("the catalogue has no context {}", context.config_name()));
        let eintraege = abschnitt
            .as_table()
            .unwrap_or_else(|| panic!("the context {} is no table", context.config_name()));
        let mut tabelle = BTreeMap::new();
        for (aktion, bindung) in eintraege {
            let wert = bindung
                .as_str()
                .unwrap_or_else(|| panic!("the binding of {aktion} is no text"));
            tabelle.insert(aktion.clone(), wert.to_string());
        }
        tabellen.insert(context, tabelle);
    }
    tabellen
}

#[test]
fn every_context_binds_the_same_actions() {
    // arrange
    let tabellen = tables();

    // act
    let tastatur: BTreeSet<String> = tabellen[&Context::Keyboard].keys().cloned().collect();

    // assert
    assert!(
        !tastatur.is_empty(),
        "the catalogue should bind some actions"
    );
    for context in Context::all() {
        let aktionen: BTreeSet<String> = tabellen[&context].keys().cloned().collect();
        assert_eq!(
            aktionen, tastatur,
            "the context {context} binds other actions than the keyboard"
        );
    }

    // WHY: the keymap reads the tables of every context and reports the
    //       conflicts of every context. A conflict is a binding that two
    //       actions of one context share. The catalogue of the repository
    //       shares three of them on purpose — and only those three.
    let keymap = Keymap::from_context_tables(&tabellen)
        .unwrap_or_else(|error| panic!("the catalogue could not be read: {error}"));
    for conflict in keymap.conflicts() {
        assert!(
            GEMEINSAM.contains(&conflict.key()),
            "the binding {} is shared by two actions without a reason: {:?}",
            conflict.key(),
            conflict.actions()
        );
    }
}
