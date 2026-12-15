// SPDX-License-Identifier: AGPL-3.0-or-later
//! The acceptance of the hex dump.
//!
//! WHAT: the test dumps the byte sequence 0x00 0x01 0x41 0x42 0xff and
//!       compares the columns of the dump with the ones that the
//!       criterion names.
//! WHY: the criterion AC-M1-32 of the acceptance names this test. The
//!       viewer (FR-52) shows a file as a hex dump, and the three columns
//!       — the offset, the bytes and the printable characters — are what
//!       makes a byte findable in a file of any size.
//! EXAMPLE:
//! cargo test -p phaircommander-viewer --test hex_dump -- --exact

#![allow(clippy::unwrap_used, clippy::expect_used)]

use phaircommander_viewer::hex::HexDump;

#[test]
fn the_dump_shows_the_offset_the_bytes_and_the_printable_characters() {
    // arrange
    let bytes = vec![0x00, 0x01, 0x41, 0x42, 0xFF];

    // act
    let dump = HexDump::new(&bytes, 0);

    // assert
    assert_eq!(dump.lines().len(), 1);
    let line = &dump.lines()[0];
    assert_eq!(line.offset, 0);
    // WHY: the bytes are written in groups of eight, and the middle of the
    //       line is separated so that the eye can count the eight bytes of
    //       a half.
    assert_eq!(line.hex, "00 01 41 42 ff");
    // WHY: the printable characters are the American ones — 0x41 and 0x42
    //       are the letters "A" and "B" — and every other byte becomes a
    //       point.
    assert_eq!(line.text, "..AB.");
}

#[test]
fn the_line_of_the_dump_carries_the_three_columns() {
    // arrange
    let bytes = vec![0x00, 0x01, 0x41, 0x42, 0xFF];

    // act
    let dump = HexDump::new(&bytes, 0);

    // assert
    let line = dump.to_lines().remove(0);
    assert!(line.starts_with("00000000"), "{line}");
    assert!(line.contains("00 01 41 42 ff"), "{line}");
    assert!(line.contains("|..AB.|"), "{line}");
}

#[test]
fn the_dump_counts_the_bytes_it_shows_and_the_bytes_of_the_file() {
    // arrange
    let bytes: Vec<u8> = (0..40_u8).collect();

    // act
    let dump = HexDump::new(&bytes, 0);

    // assert
    // WHY: sixteen bytes make a line, and forty bytes make three lines —
    //       the last one carries the four bytes that are left.
    assert_eq!(dump.lines().len(), 3);
    assert_eq!(dump.shown(), 40);
    assert_eq!(dump.total(), 40);
    assert_eq!(dump.lines()[1].offset, 16);
    assert_eq!(dump.lines()[2].offset, 32);
}

#[test]
fn the_offset_of_the_first_line_is_the_offset_of_the_file() {
    // arrange
    let bytes = vec![0x00, 0x01];

    // act
    let dump = HexDump::new(&bytes, 0x2000);

    // assert
    // WHY: the viewer shows a part of a big file, and the offset tells the
    //       user where in the file he is.
    assert_eq!(dump.lines()[0].offset, 0x2000);
}
