// SPDX-License-Identifier: AGPL-3.0-or-later
//! The metadata of a file.
//!
//! WHAT: the metadata of a file ([`FileMetadata`]) and the function that
//!       reads it ([`read`]).
//! WHY: the metadata view of the viewer (FR-55) has to tell the user what
//!       the file is: its size, its kind, the moment of its last change and
//!       its checksum. The checksum is a SHA-256, because the value has to
//!       be the one that an independent tool computes for the same file —
//!       `sha256sum` on a Linux machine, `shasum -a 256` on a macOS
//!       machine. A checksum that only the product can compute would be of
//!       no use to a user who wants to compare it with a value from
//!       somewhere else.
//! EXAMPLE:
//! ```no_run
//! use phaircommander_viewer::metadata::read;
//!
//! # fn main() -> Result<(), phaircommander_viewer::metadata::MetadataError> {
//! let metadata = read(std::path::Path::new("/notes.txt"), &b"hello".to_vec())?;
//! assert_eq!(metadata.size, 5);
//! # Ok(())
//! # }
//! ```

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use sha2::{Digest, Sha256};

use crate::content::ContentKind;

/// The metadata of a file.
///
/// WHY: the four values are the ones a user asks for when a file behaves
///       unexpectedly: how large is it, what is it, when did it change and
///       does it have the content it should have.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileMetadata {
    /// The path of the file.
    pub path: PathBuf,

    /// The size of the file in bytes.
    pub size: u64,

    /// The kind of the content of the file.
    pub kind: ContentKind,

    /// The moment of the last change, if the file system knows it.
    pub modified: Option<SystemTime>,

    /// The SHA-256 of the content, in lowercase hexadecimal.
    pub checksum: String,
}

/// Reads the metadata of a file.
///
/// WHY: the bytes come from the caller, because the reader of the viewer
///       decides what may be read and how much of it. The metadata is
///       therefore computed from the bytes that were really read, and not
///       from a second reading of the file.
///
/// EXAMPLE:
/// ```no_run
/// use phaircommander_viewer::metadata::read;
///
/// # fn main() -> Result<(), phaircommander_viewer::metadata::MetadataError> {
/// let metadata = read(std::path::Path::new("/notes.txt"), &b"hello".to_vec())?;
/// assert_eq!(metadata.size, 5);
/// # Ok(())
/// # }
/// ```
pub fn read(path: &Path, bytes: &[u8]) -> Result<FileMetadata, MetadataError> {
    let modified = std::fs::metadata(path)
        .ok()
        .and_then(|metadata| metadata.modified().ok());

    Ok(FileMetadata {
        path: path.to_path_buf(),
        size: bytes.len() as u64,
        kind: ContentKind::of(bytes),
        modified,
        checksum: checksum_of(bytes),
    })
}

/// The SHA-256 of the bytes, in lowercase hexadecimal.
///
/// WHY: the hexadecimal form is the form that every tool prints and that
///       every user can read. A user copies the value out of the metadata
///       view and compares it with the output of `sha256sum`.
///
/// EXAMPLE:
/// ```no_run
/// use phaircommander_viewer::metadata::checksum_of;
///
/// assert_eq!(
///     checksum_of(b""),
///     "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
/// );
/// ```
pub fn checksum_of(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    let digest = hasher.finalize();

    // WHY: the digest is written by hand, one nibble at a time. The
    //       alternative — a format! with a loop — is not shorter, and the
    //       loop below says what it does.
    let mut text = String::with_capacity(64);
    for byte in digest {
        text.push(nibble_to_hex(byte >> 4));
        text.push(nibble_to_hex(byte & 0x0F));
    }
    text
}

/// The hexadecimal form of a nibble.
fn nibble_to_hex(nibble: u8) -> char {
    match nibble {
        0..=9 => char::from(b'0' + nibble),
        _ => char::from(b'a' + nibble - 10),
    }
}

/// The reasons why the metadata of a file cannot be read.
#[derive(Debug, thiserror::Error)]
pub enum MetadataError {
    /// The file could not be read.
    #[error("the file {path} could not be read: {source}")]
    Io {
        /// The path of the file.
        path: PathBuf,

        /// The error the operating system reported.
        #[source]
        source: std::io::Error,
    },
}
