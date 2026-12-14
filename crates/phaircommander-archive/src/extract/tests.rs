// SPDX-License-Identifier: AGPL-3.0-or-later
//! The tests of the modes of the extraction.
//! WHAT: the modes of the extraction and the width of the bits of a mode.
//!
//! WHY: the modes are the thing that the systems disagree about. The width
//!       of the bits of a mode is the width of the system — thirty-two bits
//!       on Linux, sixteen on macOS and on the BSDs — and a hard-coded
//!       number builds on Linux only. The tests stand in a file of their
//!       own, so that the extraction itself stays readable.

//! EXAMPLE:
//! cargo test -p phaircommander-archive --lib extract::tests

use super::*;
use crate::limits::{EXTRACTED_DIRECTORY_MODE, EXTRACTED_FILE_MODE};
// WHY: the tests of the modes stand in this file, because the modes are
//       the thing that the systems disagree about. The rule that forbids a
//       panic applies to the production code, and it is enforced there.

#[test]
fn the_bits_of_a_mode_have_the_width_of_the_system() {
    // arrange, act, assert — the width of the bits of a mode is the
    // width of the system: thirty-two bits on Linux, sixteen on macOS
    // and on the BSDs. A hard-coded number builds on Linux only.
    assert_eq!(
        std::mem::size_of::<ModeBits>(),
        std::mem::size_of::<rustix::fs::Mode>()
    );
}

#[test]
fn the_kind_of_an_entry_is_recognised() {
    // arrange
    let symlink = ModeBits::try_from(0o120_777_u32).unwrap_or(ModeBits::MAX);
    let directory = ModeBits::try_from(0o040_755_u32).unwrap_or(ModeBits::MAX);
    let file = ModeBits::try_from(0o100_644_u32).unwrap_or(ModeBits::MAX);

    // act, assert
    assert!(is_symbolic_link(symlink));
    assert!(!is_directory(symlink));
    assert!(is_directory(directory));
    assert!(!is_symbolic_link(directory));
    assert!(!is_directory(file));
}

#[test]
fn the_mode_of_the_limits_fits_on_every_system() {
    // arrange, act, assert — the limits of the archive carry the bits
    // of a mode as a plain number, and that number has to fit into the
    // bits of the system.
    assert!(!mode_of(EXTRACTED_FILE_MODE).is_empty());
    assert!(!mode_of(EXTRACTED_DIRECTORY_MODE).is_empty());
}
