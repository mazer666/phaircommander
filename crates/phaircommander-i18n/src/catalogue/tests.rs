// SPDX-License-Identifier: AGPL-3.0-or-later
//! The tests of the catalogue and of the lookup.
//!
//! WHAT: the tests of the lookup chain, of the fallback to English and of
//!       the fallback to the key itself.
//! WHY: the promise of the specification (FR-122) is that a missing
//!       translation never produces an empty label. The promise has to be
//!       proven with a catalogue that really lacks a key, and not only with
//!       the shipped catalogues, which carry every key in every language.
//! EXAMPLE: `cargo test -p phaircommander-i18n missing_key`

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeSet;

use super::*;

/// The translator of a locale, or a panic with the reason.
fn translator(directory: &str) -> Translator {
    let locale = Locale::of(directory);
    match Translator::new(locale) {
        Ok(translator) => translator,
        Err(error) => panic!("the catalogue should be readable: {error}"),
    }
}

#[test]
fn a_number_that_carries_a_value_is_written_with_the_separators_of_the_locale() {
    // act
    let german = translator("de").text_with_arguments(
        "panel-status-entries",
        &[("count".to_string(), MessageValue::Number(1_234))],
    );
    let english = translator("en").text_with_arguments(
        "panel-status-entries",
        &[("count".to_string(), MessageValue::Number(1_234))],
    );
    let one = translator("en").text_with_arguments(
        "panel-status-entries",
        &[("count".to_string(), MessageValue::Number(1))],
    );

    // assert
    // WHY: the number is handed over as a number and not as a text. The
    //       catalogue therefore writes it with the separators of its own
    //       language, and the German one carries the point where the
    //       English one carries the comma (FR-123).
    assert!(
        german.contains("1.234"),
        "the German catalogue should write the point: {german}"
    );
    assert!(
        english.contains("1,234"),
        "the English catalogue should write the comma: {english}"
    );
    // WHY: the plural rule selects with the raw number, and the text
    //       shows the number of the language.
    assert_eq!(one, "1 entry");
}

#[test]
fn a_text_that_carries_a_value_reaches_the_message() {
    // act
    let text = translator("en").text_with_arguments(
        "error-transfer-same-panel",
        &[("side".to_string(), MessageValue::Text("left".to_string()))],
    );

    // assert
    assert!(
        text.contains("left"),
        "the message should carry the value: {text}"
    );
}

/// A translator whose German catalogue lacks one key.
///
/// WHY: the shipped catalogues carry every key in every language, so a
///       catalogue that really lacks a key cannot be read from the files
///       under `locales/`. The helper builds such a pair of catalogues:
///       a German one without the key `common-ok` and an English one
///       with it.
fn translator_with_a_gap_in_german() -> Translator {
    let german = Locale::of("de");
    let english = Locale::english();

    let (german_bundle, german_keys) =
        match bundle_from_source(&german, "common-cancel = Abbrechen\n") {
            Ok(bundle) => bundle,
            Err(error) => panic!("the German catalogue should be readable: {error}"),
        };
    let (english_bundle, english_keys) =
        match bundle_from_source(&english, "common-cancel = Cancel\ncommon-ok = OK\n") {
            Ok(bundle) => bundle,
            Err(error) => panic!("the English catalogue should be readable: {error}"),
        };

    let mut keys = BTreeSet::new();
    keys.extend(german_keys);
    keys.extend(english_keys);

    Translator::from_bundles(
        vec![german, english],
        vec![german_bundle, english_bundle],
        keys,
    )
}

#[test]
fn a_missing_key_in_german_falls_back_to_the_english_text() {
    // WHY: FR-122 — a key that is missing in the requested language is
    //       answered with the text of the next language of the chain.
    // arrange
    let translator = translator_with_a_gap_in_german();

    // act
    let text = translator.text("common-ok");

    // assert
    assert_eq!(text, "OK");
    assert!(!text.is_empty());
}

#[test]
fn a_missing_key_in_every_catalogue_answers_with_the_key_itself() {
    // WHY: FR-122 — the last step of the chain is the key itself. An
    //       empty label cannot be diagnosed, a visible key can.
    // arrange
    let translator = translator_with_a_gap_in_german();

    // act
    let text = translator.text("a-key-that-nobody-wrote");

    // assert
    assert_eq!(text, "a-key-that-nobody-wrote");
    assert!(!text.is_empty());
}

#[test]
fn a_missing_key_never_empties_the_label_and_never_panics() {
    // WHY: the lookup is called with the key of a message that a
    //       translator has not written yet. The answer has to be a text
    //       in every case, and the call must not stop the program.
    // arrange
    let translator = translator_with_a_gap_in_german();
    let keys = [
        "",
        " ",
        "a-key-with-a-dot.in.it",
        "a-key-with-a-dash-in-it",
        "a-key-with-a-brace-{in-it",
        "UPPER_CASE",
        "a-very-long-key-that-nobody-wrote-and-that-goes-on-and-on-for-a-while",
    ];

    // act, assert
    for key in keys {
        let text = translator.text(key);
        assert!(!text.is_empty(), "the key `{key}` produced an empty text");
    }
}
