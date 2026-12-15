// SPDX-License-Identifier: AGPL-3.0-or-later
//! The acceptance of the recognition of the character set.
//!
//! WHAT: the test builds one file per character set and compares the
//!       decoded text with the text that was written.
//! WHY: the criterion AC-M1-31 of the acceptance names this test. The
//!       viewer (FR-51) shows a text in the character set the file has, and
//!       a file that is decoded in the wrong character set shows nonsense
//!       to the user. The umlauts and the characters outside of Latin are
//!       the ones that tell the character sets apart.
//! EXAMPLE:
//! cargo test -p phaircommander-viewer --test text_encoding_detection -- --exact

#![allow(clippy::unwrap_used, clippy::expect_used)]

use phaircommander_viewer::encoding::Encoding;

/// The text of the test — it carries an umlaut and a character outside of
/// Latin.
const TEXT: &str = "Grüße 世界";

/// The bytes of the text in UTF-8.
fn utf8() -> Vec<u8> {
    TEXT.as_bytes().to_vec()
}

/// The bytes of the text in UTF-16 in the little-endian order.
fn utf16_le() -> Vec<u8> {
    let mut bytes = Vec::new();
    for unit in TEXT.encode_utf16() {
        bytes.extend_from_slice(&unit.to_le_bytes());
    }
    bytes
}

/// The bytes of the text in UTF-16 in the big-endian order.
fn utf16_be() -> Vec<u8> {
    let mut bytes = Vec::new();
    for unit in TEXT.encode_utf16() {
        bytes.extend_from_slice(&unit.to_be_bytes());
    }
    bytes
}

#[test]
fn a_text_in_utf8_is_recognised_and_read() {
    // arrange
    let bytes = utf8();

    // act
    let encoding = Encoding::detect(&bytes);

    // assert
    assert_eq!(encoding, Encoding::Utf8);
    assert_eq!(encoding.decode(&bytes).as_deref(), Some(TEXT));
}

#[test]
fn a_text_in_utf16_with_the_mark_is_recognised_and_read() {
    // arrange
    let mut bytes = Encoding::Utf16Le.byte_order_mark().to_vec();
    bytes.extend_from_slice(&utf16_le());

    // act
    let encoding = Encoding::detect(&bytes);

    // assert
    // WHY: the mark is not a character of the text, and the viewer takes it
    //       away before it reads the text.
    assert_eq!(encoding, Encoding::Utf16Le);
    assert_eq!(encoding.decode(&bytes).as_deref(), Some(TEXT));
}

#[test]
fn a_text_in_utf16_in_the_big_endian_order_with_the_mark_is_recognised() {
    // arrange
    let mut bytes = Encoding::Utf16Be.byte_order_mark().to_vec();
    bytes.extend_from_slice(&utf16_be());

    // act
    let encoding = Encoding::detect(&bytes);

    // assert
    assert_eq!(encoding, Encoding::Utf16Be);
    assert_eq!(encoding.decode(&bytes).as_deref(), Some(TEXT));
}

#[test]
fn a_text_in_utf16_without_the_mark_is_recognised() {
    // arrange
    // WHY: the null bytes behind every byte of an ASCII character are the
    //       sign of the little-endian order.
    let bytes = utf16_le();

    // act
    let encoding = Encoding::detect(&bytes);

    // assert
    assert_eq!(encoding, Encoding::Utf16Le);
    assert_eq!(encoding.decode(&bytes).as_deref(), Some(TEXT));
}

#[test]
fn a_text_in_utf16_in_the_big_endian_order_without_the_mark_is_recognised() {
    // arrange
    let bytes = utf16_be();

    // act
    let encoding = Encoding::detect(&bytes);

    // assert
    assert_eq!(encoding, Encoding::Utf16Be);
    assert_eq!(encoding.decode(&bytes).as_deref(), Some(TEXT));
}

#[test]
fn bytes_that_are_no_text_are_recognised_as_no_text() {
    // arrange
    // WHY: the bytes carry no null byte and no valid UTF-8 — the two signs
    //       of a text are missing, so the file is no text.
    let bytes = vec![0xFD, 0x80, 0x81, 0x82];

    // act
    let encoding = Encoding::detect(&bytes);

    // assert
    assert_eq!(encoding, Encoding::Binary);
    assert_eq!(encoding.decode(&bytes), None);
}

#[test]
fn the_recognition_errs_on_the_side_of_the_text() {
    // arrange
    // WHY: the recognition prefers a text over nonsense. A file that is
    //       shown as gibberish is better than a text that is refused.
    let bytes = vec![0x00, 0x01, 0xFF, 0xFE, 0x00, 0x03];

    // act
    let encoding = Encoding::detect(&bytes);

    // assert
    assert_eq!(encoding, Encoding::Utf16Be);
}
