// SPDX-License-Identifier: AGPL-3.0-or-later
//! The checksum of the integrity check of an archive.
//!
//! WHAT: the CRC-32 of the container formats ([{Crc32}]).
//! WHY: the ZIP format and the 7z format store a CRC-32 with every entry,
//!       and the integrity check of FR-71 compares the checksum of the entry
//!       with the value the container stores. The algorithm is the one of the
//!       IEEE 802.3 — the same one that the container crates use — and it is
//!       written down here, so that the check does not depend on a crate
//!       that only exists as a dependency of a dependency.
//! EXAMPLE:
//! ```no_run
//! use phaircommander_archive::crc32::Crc32;
//!
//! let mut checksum = Crc32::new();
//! checksum.update(b"123456789");
//! assert_eq!(checksum.finish(), 0xcbf4_3926);
//! ```
//! BOUNDARY: this module computes a checksum of bytes. It reads no file and
//!       writes no file.

use std::sync::OnceLock;

/// The polynomial of the CRC-32, in its reversed form.
const POLYNOMIAL: u32 = 0xedb8_8320;

/// The number of slices that the fast path consumes at a time.
const SLICES: usize = 16;

/// The number of bytes that the fast path consumes at a time.
const SLICE_SIZE: usize = 16;

/// The tables of the CRC-32 polynomial, one per slice.
///
/// WHY: the fast path consumes sixteen bytes at a time, and every slice of
///       them needs a table of its own. The table of the first slice is the
///       plain table of the polynomial; the table of the next slice carries
///       the result of the previous one eight bits further. The tables are
///       built once and kept for the life of the program.
///
/// WHY: the table is written down here and not taken from the crate of the
///       core: a crate below `crates/` may not depend on a sibling crate (the
///       rule of the workspace), and the checksum of the archive must not
///       depend on a crate of the tree that is not there.
fn slices() -> &'static [[u32; 256]; SLICES] {
    static TABLES: OnceLock<[[u32; 256]; SLICES]> = OnceLock::new();
    TABLES.get_or_init(|| {
        let mut tables = [[0_u32; 256]; SLICES];
        for (index, entry) in tables[0].iter_mut().enumerate() {
            let mut value = index as u32;
            for _ in 0..8 {
                value = if value & 1 == 1 {
                    POLYNOMIAL ^ (value >> 1)
                } else {
                    value >> 1
                };
            }
            *entry = value;
        }
        // WHY: the base table and the previous slice are copied into the
        //       stack, because a table that is written and a table that is
        //       read may not be the same table.
        let base = tables[0];
        for slice in 1..SLICES {
            let previous = tables[slice - 1];
            for (index, entry) in tables[slice].iter_mut().enumerate() {
                *entry = (previous[index] >> 8) ^ base[(previous[index] & 0xFF) as usize];
            }
        }
        tables
    })
}

/// The checksum of a stream of bytes.
///
/// WHY: the checksum is computed while the content is read, so that the
///       integrity check never has to hold a whole entry in the memory.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Crc32 {
    state: u32,
}

impl Crc32 {
    /// Builds an empty checksum.
    ///
    /// EXAMPLE:
    /// ```no_run
    /// use phaircommander_archive::crc32::Crc32;
    ///
    /// let checksum = Crc32::new();
    /// assert_eq!(checksum.finish(), 0);
    /// ```
    pub const fn new() -> Self {
        Self { state: 0xffff_ffff }
    }

    /// Adds bytes to the checksum.
    ///
    /// EXAMPLE:
    /// ```no_run
    /// use phaircommander_archive::crc32::Crc32;
    ///
    /// let mut checksum = Crc32::new();
    /// checksum.update(b"1234");
    /// checksum.update(b"56789");
    /// assert_eq!(checksum.finish(), 0xcbf4_3926);
    /// ```
    pub fn update(&mut self, bytes: &[u8]) {
        let tables = slices();
        let mut state = self.state;
        let (blocks, remainder) = bytes.as_chunks::<SLICE_SIZE>();
        for block in blocks {
            // WHY: the byte that enters the checksum first is shifted the
            //       most — it passes through fifteen tables, the byte that
            //       enters last through one. The four bytes of a group
            //       therefore use the four tables of their group, and the
            //       group of the first bytes uses the highest ones.
            state ^= u32::from_le_bytes([block[0], block[1], block[2], block[3]]);
            state = tables[15][(state & 0xFF) as usize]
                ^ tables[14][((state >> 8) & 0xFF) as usize]
                ^ tables[13][((state >> 16) & 0xFF) as usize]
                ^ tables[12][((state >> 24) & 0xFF) as usize]
                ^ tables[11][block[4] as usize]
                ^ tables[10][block[5] as usize]
                ^ tables[9][block[6] as usize]
                ^ tables[8][block[7] as usize]
                ^ tables[7][block[8] as usize]
                ^ tables[6][block[9] as usize]
                ^ tables[5][block[10] as usize]
                ^ tables[4][block[11] as usize]
                ^ tables[3][block[12] as usize]
                ^ tables[2][block[13] as usize]
                ^ tables[1][block[14] as usize]
                ^ tables[0][block[15] as usize];
        }
        for byte in remainder {
            let index = ((state ^ u32::from(*byte)) & 0xFF) as usize;
            state = tables[0][index] ^ (state >> 8);
        }
        self.state = state;
    }

    /// The checksum of the bytes that were added.
    ///
    /// EXAMPLE:
    /// ```no_run
    /// use phaircommander_archive::crc32::Crc32;
    ///
    /// let mut checksum = Crc32::new();
    /// checksum.update(b"");
    /// assert_eq!(checksum.finish(), 0);
    /// ```
    pub const fn finish(&self) -> u32 {
        !self.state
    }
}

impl Default for Crc32 {
    /// Builds an empty checksum.
    ///
    /// EXAMPLE:
    /// ```no_run
    /// use phaircommander_archive::crc32::Crc32;
    ///
    /// assert_eq!(Crc32::default().finish(), 0);
    /// ```
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
// WHY: a test may fail loudly when its arrangement is wrong. The rule
// that forbids a panic applies to the production code, and it is enforced
// there.
mod tests {
    use super::*;

    #[test]
    fn the_checksum_of_the_test_vector_is_the_one_of_the_standard() {
        // act
        let mut checksum = Crc32::new();
        checksum.update(b"123456789");

        // assert
        assert_eq!(checksum.finish(), 0xcbf4_3926);
    }

    #[test]
    fn the_checksum_of_an_empty_input_is_zero() {
        // act, assert
        assert_eq!(Crc32::new().finish(), 0);
    }

    #[test]
    fn the_checksum_does_not_depend_on_the_chunks_it_is_given_in() {
        // act
        let mut whole = Crc32::new();
        whole.update(b"123456789");
        let mut parts = Crc32::new();
        parts.update(b"123");
        parts.update(b"456");
        parts.update(b"789");

        // assert
        assert_eq!(whole.finish(), parts.finish());
    }

    /// The checksum of the plain algorithm, byte by byte.
    ///
    /// WHY: the fast path of the product consumes sixteen bytes at a time.
    ///       A test that compares it with the plain algorithm proves that
    ///       the fast path computes the same checksum and not another one.
    fn plain_checksum(bytes: &[u8]) -> u32 {
        let mut state = 0xFFFF_FFFF_u32;
        for byte in bytes {
            state ^= u32::from(*byte);
            for _ in 0..8 {
                // WHY: the shift and the polynomial are chosen by the lowest
                // bit of the state. The mask carries the choice into the
                // polynomial without a branch.
                let mask = 0u32.wrapping_sub(state & 1);
                state = (state >> 1) ^ (POLYNOMIAL & mask);
            }
        }
        !state
    }

    #[test]
    fn the_fast_path_computes_the_same_checksum_as_the_plain_one() {
        // arrange
        // WHY: the data is not a text and not a repetition — the blocks of
        //       sixteen bytes have to differ from each other, otherwise a
        //       wrong table would still give the right answer.
        let mut data: Vec<u8> = (0..4096_u32)
            .map(|index| (index.wrapping_mul(2_654_435_761) >> 13) as u8)
            .collect();

        // act
        for length in 0..=data.len() {
            let mut fast = Crc32::new();
            fast.update(&data[..length]);
            let plain = plain_checksum(&data[..length]);

            // assert
            assert_eq!(
                fast.finish(),
                plain,
                "the two algorithms differ at the length {length}"
            );
            data.rotate_left(1);
        }
    }

    #[test]
    fn a_changed_byte_changes_the_checksum() {
        // act
        let mut first = Crc32::new();
        first.update(b"123456789");
        let mut second = Crc32::new();
        second.update(b"123456780");

        // assert
        assert_ne!(first.finish(), second.finish());
    }
}
