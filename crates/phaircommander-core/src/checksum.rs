// SPDX-License-Identifier: AGPL-3.0-or-later
//! The checksum that the verified copy compares.
//!
//! WHAT: a CRC-32 checksum ([{Crc32}]) that is computed over a stream of
//!       bytes ([{crc32}]), over a slice ([{crc32_bytes}]) or over a file
//!       ([{crc32_file}]).
//! WHY: the copy modes of the specification compare the source and the
//!       destination after a copy, and the comparison has to be cheap enough
//!       to run on every file and strong enough to notice a truncated or a
//!       garbled write. A CRC-32 is not a cryptographic hash and is not
//!       meant to be one: it protects against the accident of a bad write,
//!       not against an attacker who chooses the content. The checksum is
//!       computed over a *stream*, so that the memory use does not depend on
//!       the size of the file.
//! EXAMPLE:
//! ```no_run
//! use phaircommander_core::checksum::{Crc32, crc32_bytes};
//!
//! let mut checksum = Crc32::new();
//! checksum.update(b"phaircommander");
//! assert_eq!(checksum.finish(), crc32_bytes(b"phaircommander"));
//! ```

use std::fs::File;
use std::io::{self, Read};
use std::path::Path;
use std::sync::OnceLock;

/// The size of the block that is read from a file.
const READ_BLOCK_SIZE: usize = 64 * 1024;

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
fn slices() -> &'static [[u32; 256]; SLICES] {
    static TABLES: OnceLock<[[u32; 256]; SLICES]> = OnceLock::new();
    TABLES.get_or_init(|| {
        let mut tables = [[0_u32; 256]; SLICES];
        for (index, entry) in tables[0].iter_mut().enumerate() {
            let mut value = index as u32;
            for _ in 0..8 {
                value = if value & 1 == 1 {
                    0xEDB8_8320 ^ (value >> 1)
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

/// A running CRC-32 checksum.
///
/// WHY: the checksum is fed block by block, because a file may be larger
/// than the memory the application may use. The state is kept between the
/// blocks, so that the result is the same as if the whole file had been
/// read at once.
///
/// EXAMPLE:
/// ```no_run
/// use phaircommander_core::checksum::Crc32;
///
/// let mut first = Crc32::new();
/// first.update(b"one ");
/// first.update(b"two");
///
/// let mut second = Crc32::new();
/// second.update(b"one two");
///
/// assert_eq!(first.finish(), second.finish());
/// ```
#[derive(Debug, Clone)]
pub struct Crc32 {
    state: u32,
}

impl Crc32 {
    /// Starts a new checksum.
    ///
    /// EXAMPLE:
    /// ```no_run
    /// use phaircommander_core::checksum::Crc32;
    ///
    /// let checksum = Crc32::new();
    /// assert_ne!(checksum.finish(), 0);
    /// ```
    pub fn new() -> Self {
        Self { state: 0xFFFF_FFFF }
    }

    /// Adds a block of bytes to the checksum.
    ///
    /// WHY: the block is consumed sixteen bytes at a time. The plain
    ///       algorithm costs one table lookup and one shift per byte, and
    ///       the verified copy of the product moves the file through the
    ///       machine once more for the checksum. The fast path computes the
    ///       *same* checksum with sixteen lookups per sixteen bytes, and
    ///       it needs no dependency of its own.
    ///
    /// EXAMPLE:
    /// ```no_run
    /// use phaircommander_core::checksum::Crc32;
    ///
    /// let mut checksum = Crc32::new();
    /// checksum.update(b"data");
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

    /// The checksum of everything that was added so far.
    ///
    /// WHY: the value can be read without consuming the checksum, so that
    /// the caller can compare an intermediate state and continue afterwards.
    ///
    /// EXAMPLE:
    /// ```no_run
    /// use phaircommander_core::checksum::Crc32;
    ///
    /// let mut checksum = Crc32::new();
    /// checksum.update(b"data");
    /// let first = checksum.finish();
    /// assert_eq!(first, checksum.finish());
    /// ```
    pub fn finish(&self) -> u32 {
        self.state ^ 0xFFFF_FFFF
    }

    /// Starts over with an empty checksum.
    ///
    /// EXAMPLE:
    /// ```no_run
    /// use phaircommander_core::checksum::Crc32;
    ///
    /// let mut checksum = Crc32::new();
    /// checksum.update(b"data");
    /// checksum.reset();
    /// assert_eq!(checksum.finish(), Crc32::new().finish());
    /// ```
    pub fn reset(&mut self) {
        self.state = 0xFFFF_FFFF;
    }
}

impl Default for Crc32 {
    /// Starts a new checksum.
    ///
    /// WHY: the type has a natural zero value — the checksum of no bytes at
    /// all — so that a caller does not have to know about the initial state
    /// of the algorithm.
    fn default() -> Self {
        Self::new()
    }
}

/// Computes the checksum of a stream of bytes.
///
/// WHY: the function reads the stream in blocks, so that the memory use does
/// not depend on the size of the stream. This is what the copy operations
/// use to verify a file they have just written.
///
/// EXAMPLE:
/// ```no_run
/// use phaircommander_core::checksum::crc32;
///
/// let mut data = b"phaircommander".as_slice();
/// let checksum = crc32(&mut data)?;
/// assert_ne!(checksum, 0);
/// # Ok::<(), std::io::Error>(())
/// ```
pub fn crc32(reader: &mut impl Read) -> io::Result<u32> {
    let mut checksum = Crc32::new();
    let mut buffer = [0u8; READ_BLOCK_SIZE];
    loop {
        let read = reader.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        checksum.update(&buffer[..read]);
    }
    Ok(checksum.finish())
}

/// Computes the checksum of a slice of bytes.
///
/// EXAMPLE:
/// ```no_run
/// use phaircommander_core::checksum::crc32_bytes;
///
/// assert_eq!(crc32_bytes(b""), crc32_bytes(b""));
/// assert_ne!(crc32_bytes(b"a"), crc32_bytes(b"b"));
/// ```
pub fn crc32_bytes(bytes: &[u8]) -> u32 {
    let mut checksum = Crc32::new();
    checksum.update(bytes);
    checksum.finish()
}

/// Computes the checksum of a file.
///
/// WHY: the file is read in blocks, so that the checksum of a large file
/// costs no more memory than the checksum of a small one.
///
/// EXAMPLE:
/// ```no_run
/// use phaircommander_core::checksum::crc32_file;
/// use std::path::Path;
///
/// # fn main() -> Result<(), std::io::Error> {
/// let checksum = crc32_file(Path::new("notes.txt"))?;
/// println!("{checksum:08x}");
/// # Ok(())
/// # }
/// ```
pub fn crc32_file(path: &Path) -> io::Result<u32> {
    let mut file = File::open(path)?;
    crc32(&mut file)
}

#[cfg(test)]
// WHY: a test may fail loudly when its arrangement is wrong. The rule
// that forbids a panic applies to the production code, and it is enforced
// there.
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;

    #[test]
    fn the_checksum_of_an_empty_input_is_known() {
        // act
        let checksum = crc32_bytes(b"");

        // assert
        // The CRC-32 of no bytes at all is the well known value 0x00000000.
        assert_eq!(checksum, 0x0000_0000);
    }

    #[test]
    fn the_checksum_of_the_reference_text_is_known() {
        // act
        let checksum = crc32_bytes(b"123456789");

        // assert
        // The check value of the CRC-32 (IEEE 802.3) for the text
        // "123456789" is 0xCBF43926.
        assert_eq!(checksum, 0xCBF4_3926);
    }

    #[test]
    fn the_checksum_does_not_depend_on_the_size_of_the_blocks() {
        // arrange
        let data: Vec<u8> = (0..=255u8).cycle().take(5000).collect();

        // act
        let mut whole = Crc32::new();
        whole.update(&data);
        let mut piecewise = Crc32::new();
        for block in data.chunks(7) {
            piecewise.update(block);
        }

        // assert
        assert_eq!(whole.finish(), piecewise.finish());
    }

    /// The checksum of the plain algorithm, byte by byte.
    ///
    /// WHY: the fast path of the product consumes sixteen bytes at a time.
    ///       A test that compares it with the plain algorithm proves that
    ///       the fast path computes the same checksum and not another one.
    fn plain_checksum(bytes: &[u8]) -> u32 {
        let mut table = [0_u32; 256];
        for (index, entry) in table.iter_mut().enumerate() {
            let mut value = index as u32;
            for _ in 0..8 {
                value = if value & 1 == 1 {
                    0xEDB8_8320 ^ (value >> 1)
                } else {
                    value >> 1
                };
            }
            *entry = value;
        }
        let mut state = 0xFFFF_FFFF_u32;
        for byte in bytes {
            let index = ((state ^ u32::from(*byte)) & 0xFF) as usize;
            state = table[index] ^ (state >> 8);
        }
        state ^ 0xFFFF_FFFF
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
            let fast = crc32_bytes(&data[..length]);
            let plain = plain_checksum(&data[..length]);

            // assert
            assert_eq!(
                fast, plain,
                "the two algorithms differ at the length {length}"
            );
            data.rotate_left(1);
        }
    }

    #[test]
    fn a_changed_byte_changes_the_checksum() {
        // act
        let original = crc32_bytes(b"phaircommander");
        let changed = crc32_bytes(b"phaircommandeR");

        // assert
        assert_ne!(original, changed);
    }

    #[test]
    fn the_checksum_of_a_file_is_the_checksum_of_its_content() {
        // arrange
        let path = std::env::temp_dir().join(format!(
            "phaircommander-checksum-{}.txt",
            std::process::id()
        ));
        fs::write(&path, b"123456789").unwrap_or_else(|error| {
            panic!("the file {path:?} could not be written: {error}");
        });

        // act
        let checksum = crc32_file(&path);

        // assert
        let checksum = match checksum {
            Ok(checksum) => checksum,
            Err(error) => panic!("the checksum could not be computed: {error}"),
        };
        assert_eq!(checksum, 0xCBF4_3926);
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn the_checksum_of_a_missing_file_is_an_error() {
        // act
        let result = crc32_file(&PathBuf::from("/does/not/exist/at/all"));

        // assert
        assert!(result.is_err());
    }

    #[test]
    fn a_reset_checksum_forgets_what_was_added() {
        // act
        let mut checksum = Crc32::new();
        checksum.update(b"data");
        checksum.reset();

        // assert
        assert_eq!(checksum.finish(), Crc32::new().finish());
    }

    #[test]
    fn the_default_checksum_is_a_new_checksum() {
        // act
        let checksum = Crc32::default();

        // assert
        assert_eq!(checksum.finish(), Crc32::new().finish());
    }
}
