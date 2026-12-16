// SPDX-License-Identifier: AGPL-3.0-or-later
//! The acceptance of the contrast of the theme.
//!
//! WHAT: the test reads the colours of the light and of the dark theme and
//!       computes the ratio of the text and of the focus frame to the
//!       background.
//! WHY:  the criterion AC-M2-34 names this test. A text that cannot be read
//!       is a text that the product does not offer to a user whose eyes are
//!       not twenty years old: the ratio of the text to the background has
//!       to be at least 4.5:1, and the frame that shows the focus at least
//!       3:1 (NFR-11).
//! EXAMPLE:
//! cargo test -p phaircommander-ui --test contrast_ratios -- --exact

#![allow(clippy::unwrap_used, clippy::expect_used)]

use phaircommander_ui::{Palette, contrast_ratio};

/// The lowest ratio of a text on its background.
const TEXT_MINIMUM: f32 = 4.5;

/// The lowest ratio of the frame that shows the focus.
const FOCUS_MINIMUM: f32 = 3.0;

#[test]
fn the_text_of_the_light_theme_is_readable() {
    // arrange
    let palette = Palette::light();

    // act
    let ratio = contrast_ratio(palette.text, palette.background);

    // assert
    assert!(
        ratio >= TEXT_MINIMUM,
        "the ratio of the text is {ratio}, it has to be at least {TEXT_MINIMUM}"
    );
}

#[test]
fn the_text_of_the_dark_theme_is_readable() {
    // arrange
    let palette = Palette::dark();

    // act
    let ratio = contrast_ratio(palette.text, palette.background);

    // assert
    assert!(
        ratio >= TEXT_MINIMUM,
        "the ratio of the text is {ratio}, it has to be at least {TEXT_MINIMUM}"
    );
}

#[test]
fn the_frame_of_the_focus_is_visible_in_both_themes() {
    // act, assert
    let light = contrast_ratio(Palette::light().focus_frame, Palette::light().background);
    let dark = contrast_ratio(Palette::dark().focus_frame, Palette::dark().background);

    assert!(
        light >= FOCUS_MINIMUM,
        "the ratio of the light frame is {light}, it has to be at least {FOCUS_MINIMUM}"
    );
    assert!(
        dark >= FOCUS_MINIMUM,
        "the ratio of the dark frame is {dark}, it has to be at least {FOCUS_MINIMUM}"
    );
}

#[test]
fn the_dimmed_text_is_readable_in_both_themes() {
    // act, assert
    let light = contrast_ratio(Palette::light().text_dimmed, Palette::light().background);
    let dark = contrast_ratio(Palette::dark().text_dimmed, Palette::dark().background);

    // WHY: the dimmed text names the secondary information of the panel. It
    //       is dimmed, but it still has to be read.
    assert!(
        light >= TEXT_MINIMUM,
        "the ratio of the dimmed text of the light theme is {light}"
    );
    assert!(
        dark >= TEXT_MINIMUM,
        "the ratio of the dimmed text of the dark theme is {dark}"
    );
}
