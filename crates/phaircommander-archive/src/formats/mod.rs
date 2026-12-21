// SPDX-License-Identifier: AGPL-3.0-or-later
//! The container formats of PhairCommander.
//!
//! WHAT: the traits that a container format implements, the detection of the
//!       format of a file and the three adapters — ZIP, TAR and 7z.
//! WHY: the container crates parse a container and nothing else. Every
//!       decision about *where* an entry is written, whether it is written at
//!       all and with which permissions is made by the extraction of this
//!       crate. That is what makes the hardening of the specification a
//!       property of the project and not of a dependency.
//! EXAMPLE:
//! ```no_run
//! use phaircommander_archive::formats::{ContainerFormat, detect_format};
//!
//! # fn main() -> Result<(), phaircommander_archive::ArchiveError> {
//! let format = detect_format(std::path::Path::new("holiday.zip"))?;
//! assert_eq!(format, ContainerFormat::Zip);
//! # Ok(())
//! # }
//! ```

pub mod sevenz;
pub mod tar;
pub mod zip;

use std::fs::File;
use std::io::Read;
use std::path::Path;

use crate::entry::ArchiveEntry;
use crate::error::ArchiveError;

/// The container formats that the crate supports.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContainerFormat {
    /// The ZIP format.
    Zip,

    /// The TAR format, with or without a compression.
    Tar,

    /// The 7z format.
    SevenZ,
}

impl ContainerFormat {
    /// Every container format that the crate supports, in a stable order.
    ///
    /// WHY: the about dialog of the application names the formats that the
    ///       application really opens (FR-60). The list comes from the
    ///       enumeration, so it cannot name a format that does not exist.
    ///
    /// EXAMPLE:
    /// ```no_run
    /// use phaircommander_archive::formats::ContainerFormat;
    ///
    /// assert_eq!(ContainerFormat::all().len(), 3);
    /// ```
    pub const fn all() -> [ContainerFormat; 3] {
        [
            ContainerFormat::Zip,
            ContainerFormat::Tar,
            ContainerFormat::SevenZ,
        ]
    }

    /// The name of the format, as the user knows it.
    ///
    /// EXAMPLE:
    /// ```no_run
    /// use phaircommander_archive::formats::ContainerFormat;
    ///
    /// assert_eq!(ContainerFormat::Zip.name(), "ZIP");
    /// ```
    pub const fn name(&self) -> &'static str {
        match self {
            ContainerFormat::Zip => "ZIP",
            ContainerFormat::Tar => "TAR",
            ContainerFormat::SevenZ => "7z",
        }
    }
}

/// The compression that a TAR container uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TarCompression {
    /// No compression at all.
    None,

    /// GZip.
    Gzip,

    /// BZip2.
    BZip2,

    /// XZ.
    Xz,

    /// Zstd.
    Zstd,
}

impl TarCompression {
    /// Every compression that a TAR container may use, in a stable order.
    ///
    /// WHY: the TAR adapter reads five ways of packing, and the about
    ///       dialog names them (FR-60). The list comes from the
    ///       enumeration, so it cannot name a compression that the adapter
    ///       does not read.
    ///
    /// EXAMPLE:
    /// ```no_run
    /// use phaircommander_archive::formats::TarCompression;
    ///
    /// assert_eq!(TarCompression::all().len(), 5);
    /// ```
    pub const fn all() -> [TarCompression; 5] {
        [
            TarCompression::None,
            TarCompression::Gzip,
            TarCompression::BZip2,
            TarCompression::Xz,
            TarCompression::Zstd,
        ]
    }

    /// The name of the compression, as the user knows it.
    ///
    /// EXAMPLE:
    /// ```no_run
    /// use phaircommander_archive::formats::TarCompression;
    ///
    /// assert_eq!(TarCompression::Gzip.name(), "GZip");
    /// ```
    pub const fn name(&self) -> &'static str {
        match self {
            TarCompression::None => "uncompressed",
            TarCompression::Gzip => "GZip",
            TarCompression::BZip2 => "BZip2",
            TarCompression::Xz => "XZ",
            TarCompression::Zstd => "Zstd",
        }
    }
}

/// The decision of the visitor about the entry it has just seen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VisitDecision {
    /// The extraction continues with the next entry.
    Continue,

    /// The extraction stops; the remaining entries are not read.
    Stop,
}

/// The visitor that the extraction is.
///
/// WHY: the visitor owns the rules — the limits, the path resolution, the
///       permissions — and the adapter only owns the container. The content
///       of an entry is handed over as a reader, so that a large entry never
///       has to be held in memory.
pub trait EntryVisitor {
    /// Handles one entry of the archive.
    ///
    /// The content is {None} for an entry that has none: a directory or a
    /// link.
    fn visit(
        &mut self,
        entry: &ArchiveEntry,
        content: Option<&mut dyn Read>,
    ) -> Result<VisitDecision, ArchiveError>;

    /// Whether the container crate may skip the check of its own checksum.
    ///
    /// WHY: the container crates check the checksum of an entry while they
    ///       read it and report a failure without naming the entry. The
    ///       integrity check of this project compares the checksum itself, so
    ///       that its report can name the entry that differs and the value it
    ///       found. The extraction leaves the check of the container switched
    ///       on — two checks are better than one.
    fn skips_container_checksum(&self) -> bool {
        false
    }
}

/// A reader of one container format.
pub trait ArchiveReader {
    /// Hands every entry of the archive to the visitor.
    ///
    /// WHY: the reader never writes anything itself. The extraction decides
    ///       what happens with an entry, and the reader only reports what the
    ///       container carries.
    fn for_each_entry(&mut self, visitor: &mut dyn EntryVisitor) -> Result<(), ArchiveError>;
}

/// A writer of one container format.
pub trait ArchiveWriter {
    /// Adds a file with the given content to the archive.
    ///
    /// The size is the number of bytes the content holds. The TAR format
    /// writes it into the header of the entry; the ZIP format computes it
    /// itself.
    fn add_file(
        &mut self,
        name: &str,
        size: u64,
        content: &mut dyn Read,
    ) -> Result<(), ArchiveError>;

    /// Adds a directory to the archive.
    fn add_directory(&mut self, name: &str) -> Result<(), ArchiveError>;

    /// Adds a symbolic link to the archive.
    ///
    /// WHY: writing a link is allowed — a user may want to store one — but
    ///       reading one never creates a link on the disk.
    fn add_symlink(&mut self, name: &str, target: &str) -> Result<(), ArchiveError>;

    /// Finishes the archive and writes everything that is left.
    fn finish(self: Box<Self>) -> Result<(), ArchiveError>;
}

/// The number of bytes that are read for the detection of the format.
const SIGNATURE_LENGTH: usize = 512;

/// The magic bytes of the formats that the crate supports.
mod signature {
    /// The magic bytes of a GZip stream.
    pub const GZIP: [u8; 2] = [0x1f, 0x8b];

    /// The magic bytes of a BZip2 stream.
    pub const BZIP2: [u8; 3] = *b"BZh";

    /// The magic bytes of an XZ stream.
    pub const XZ: [u8; 6] = [0xfd, b'7', b'z', b'X', b'Z', 0x00];

    /// The magic bytes of a Zstd stream.
    pub const ZSTD: [u8; 4] = [0x28, 0xb5, 0x2f, 0xfd];

    /// The magic bytes of a ZIP archive.
    pub const ZIP: [u8; 4] = [b'P', b'K', 0x03, 0x04];

    /// The magic bytes of an empty ZIP archive.
    pub const ZIP_EMPTY: [u8; 4] = [b'P', b'K', 0x05, 0x06];

    /// The magic bytes of a 7z archive.
    pub const SEVENZ: [u8; 6] = [b'7', b'z', 0xbc, 0xaf, 0x27, 0x1c];

    /// The marker of a TAR archive, at the offset 257.
    pub const TAR: [u8; 5] = *b"ustar";
}

/// Returns the first bytes of a file.
///
/// WHY: the detection of a format must not read the whole file, and it must
///       not depend on the name of the file — the name of an archive is
///       chosen by its sender as well.
fn read_signature(path: &Path) -> Result<Vec<u8>, ArchiveError> {
    let mut file = File::open(path).map_err(|source| ArchiveError::io(path, source))?;
    let mut buffer = vec![0u8; SIGNATURE_LENGTH];
    let read = read_at_most(&mut file, &mut buffer)?;
    buffer.truncate(read);
    Ok(buffer)
}

/// Reads as many bytes as the buffer holds, without failing at the end of the
/// file.
fn read_at_most(file: &mut File, buffer: &mut [u8]) -> Result<usize, ArchiveError> {
    let mut read = 0;
    while read < buffer.len() {
        match file.read(&mut buffer[read..]) {
            Ok(0) => break,
            Ok(count) => read += count,
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(source) => return Err(ArchiveError::io("the archive", source)),
        }
    }
    Ok(read)
}

/// Detects the format of an archive.
///
/// WHY: the extension of a file is a hint, not a fact. The magic bytes of the
///       container decide what the file really is.
///
/// EXAMPLE:
/// ```no_run
/// use phaircommander_archive::formats::{ContainerFormat, detect_format};
///
/// # fn main() -> Result<(), phaircommander_archive::ArchiveError> {
/// let format = detect_format(std::path::Path::new("holiday.7z"))?;
/// assert!(matches!(format, ContainerFormat::Zip | ContainerFormat::Tar | ContainerFormat::SevenZ));
/// # Ok(())
/// # }
/// ```
pub fn detect_format(path: &Path) -> Result<ContainerFormat, ArchiveError> {
    let signature = read_signature(path)?;
    if signature.starts_with(&signature::ZIP) || signature.starts_with(&signature::ZIP_EMPTY) {
        return Ok(ContainerFormat::Zip);
    }
    if signature.starts_with(&signature::SEVENZ) {
        return Ok(ContainerFormat::SevenZ);
    }
    if is_tar(&signature) {
        return Ok(ContainerFormat::Tar);
    }
    // WHY: a compressed stream can carry a TAR container. The bytes at the
    //       beginning of the file are then the bytes of the compression and
    //       not the bytes of the TAR, and the marker of the TAR lies further
    //       down inside the compressed stream. The container is therefore a
    //       TAR container — the compression only says how the entries are
    //       packed, and `detect_tar_compression` reads it.
    if is_compressed_stream(&signature) {
        return Ok(ContainerFormat::Tar);
    }
    Err(ArchiveError::Format {
        reason: format!("the format of {path:?} is not one of ZIP, TAR or 7z"),
    })
}

/// Whether the signature belongs to a compressed stream.
///
/// WHY: the four compressions of the TAR adapter are recognised by their
///       first bytes. The TAR container lies inside the compressed stream,
///       and the format of the file is therefore the format of the TAR.
fn is_compressed_stream(signature: &[u8]) -> bool {
    signature.starts_with(&signature::GZIP)
        || signature.starts_with(&signature::BZIP2)
        || signature.starts_with(&signature::XZ)
        || signature.starts_with(&signature::ZSTD)
}

/// Detects the compression of a TAR container.
///
/// EXAMPLE:
/// ```no_run
/// use phaircommander_archive::formats::{TarCompression, detect_tar_compression};
///
/// # fn main() -> Result<(), phaircommander_archive::ArchiveError> {
/// let compression = detect_tar_compression(std::path::Path::new("holiday.tar.gz"))?;
/// assert!(matches!(
///     compression,
///     TarCompression::None
///         | TarCompression::Gzip
///         | TarCompression::BZip2
///         | TarCompression::Xz
///         | TarCompression::Zstd
/// ));
/// # Ok(())
/// # }
/// ```
pub fn detect_tar_compression(path: &Path) -> Result<TarCompression, ArchiveError> {
    let signature = read_signature(path)?;
    if signature.starts_with(&signature::GZIP) {
        return Ok(TarCompression::Gzip);
    }
    if signature.starts_with(&signature::BZIP2) {
        return Ok(TarCompression::BZip2);
    }
    if signature.starts_with(&signature::XZ) {
        return Ok(TarCompression::Xz);
    }
    if signature.starts_with(&signature::ZSTD) {
        return Ok(TarCompression::Zstd);
    }
    Ok(TarCompression::None)
}

/// Whether the signature belongs to a TAR container.
fn is_tar(signature: &[u8]) -> bool {
    // The marker of the TAR format stands at the offset 257 of the first
    // block of the archive.
    signature.len() > 262 && signature[257..262] == signature::TAR
}

/// Opens an archive for reading and detects its format.
///
/// EXAMPLE:
/// ```no_run
/// use phaircommander_archive::formats::open_archive;
///
/// # fn main() -> Result<(), phaircommander_archive::ArchiveError> {
/// let reader = open_archive(std::path::Path::new("holiday.zip"))?;
/// # Ok(())
/// # }
/// ```
pub fn open_archive(path: &Path) -> Result<Box<dyn ArchiveReader>, ArchiveError> {
    match detect_format(path)? {
        ContainerFormat::Zip => Ok(Box::new(zip::ZipArchiveReader::open(path)?)),
        ContainerFormat::Tar => {
            let compression = detect_tar_compression(path)?;
            Ok(Box::new(tar::TarArchiveReader::open(path, compression)?))
        }
        ContainerFormat::SevenZ => Ok(Box::new(sevenz::SevenZArchiveReader::open(path)?)),
    }
}

/// The container formats of the crate, as the about dialog names them.
///
/// WHY: FR-60 asks the about dialog to name exactly the formats that the
///       application opens. The list comes from the enumerations of the
///       crate, so a format that the crate does not support cannot appear
///       in it and a format that the crate supports cannot be forgotten.
///
/// EXAMPLE:
/// ```no_run
/// use phaircommander_archive::formats::container_formats;
///
/// assert_eq!(container_formats().len(), 3);
/// ```
pub fn container_formats() -> Vec<String> {
    ContainerFormat::all()
        .iter()
        .map(|format| {
            let detail = match format {
                // WHY: a TAR container may be packed in five ways. A dialog
                //       that names only the word "TAR" would hide what the
                //       adapter really opens.
                ContainerFormat::Tar => TarCompression::all()
                    .iter()
                    .map(|compression| compression.name())
                    .collect::<Vec<&str>>()
                    .join(", "),
                _ => String::new(),
            };
            if detail.is_empty() {
                format.name().to_string()
            } else {
                format!("{} ({detail})", format.name())
            }
        })
        .collect()
}

#[cfg(test)]
// WHY: the helpers that collect the entries of a container exist only for
// the tests. They are not part of the crate that the application uses, so
// that the production code carries no weight it does not need.
mod test_support;

#[cfg(test)]
// WHY: the tests of the TAR adapter live in a file of their own, because
// the adapter and its tests together would be more than six hundred lines.
// The file keeps the same name as the adapter, so that a reader finds the
// tests of an adapter next to the adapter.
mod tar_tests;

#[cfg(test)]
// WHY: a test may fail loudly when its arrangement is wrong. The rule
// that forbids a panic applies to the production code, and it is enforced
// there.
mod tests {
    use super::{
        ContainerFormat, TarCompression, detect_format, detect_tar_compression, open_archive,
    };
    use crate::error::ArchiveError;
    use crate::formats::ArchiveWriter;
    use crate::formats::sevenz::SevenZArchiveWriter;
    use crate::formats::tar::TarArchiveWriter;
    use crate::formats::test_support::{TempDir, collect};
    use crate::formats::zip::ZipArchiveWriter;
    use std::io::Cursor;
    use std::path::Path;

    /// The content that the tests write and read.
    const CONTENT: &[u8] = b"the quick brown fox";

    /// The name of the file that the tests write.
    const FILE_NAME: &str = "docs/readme.md";

    /// Writes a ZIP container with one file.
    fn write_zip(path: &Path) {
        let mut writer = ZipArchiveWriter::create(path)
            .unwrap_or_else(|error| panic!("the container {path:?} could not be created: {error}"));
        let mut content = Cursor::new(CONTENT.to_vec());
        writer
            .add_file(FILE_NAME, CONTENT.len() as u64, &mut content)
            .unwrap_or_else(|error| {
                panic!("the entry {FILE_NAME:?} could not be written: {error}")
            });
        Box::new(writer).finish().unwrap_or_else(|error| {
            panic!("the container {path:?} could not be finished: {error}")
        });
    }

    /// Writes a TAR container with one file.
    fn write_tar(path: &Path, compression: TarCompression) {
        let mut writer = TarArchiveWriter::create(path, compression)
            .unwrap_or_else(|error| panic!("the container {path:?} could not be created: {error}"));
        let mut content = Cursor::new(CONTENT.to_vec());
        writer
            .add_file(FILE_NAME, CONTENT.len() as u64, &mut content)
            .unwrap_or_else(|error| {
                panic!("the entry {FILE_NAME:?} could not be written: {error}")
            });
        Box::new(writer).finish().unwrap_or_else(|error| {
            panic!("the container {path:?} could not be finished: {error}")
        });
    }

    /// Writes a 7z container with one file.
    fn write_sevenz(path: &Path) {
        let mut writer = SevenZArchiveWriter::create(path)
            .unwrap_or_else(|error| panic!("the container {path:?} could not be created: {error}"));
        let mut content = Cursor::new(CONTENT.to_vec());
        writer
            .add_file(FILE_NAME, CONTENT.len() as u64, &mut content)
            .unwrap_or_else(|error| {
                panic!("the entry {FILE_NAME:?} could not be written: {error}")
            });
        Box::new(writer).finish().unwrap_or_else(|error| {
            panic!("the container {path:?} could not be finished: {error}")
        });
    }

    #[test]
    fn a_zip_container_is_recognised_by_its_magic_bytes() {
        // arrange
        let directory = TempDir::new("detect-zip");
        let path = directory.join("archive.zip");
        write_zip(&path);

        // act
        let format = detect_format(&path)
            .unwrap_or_else(|error| panic!("the format could not be detected: {error}"));

        // assert
        assert_eq!(format, ContainerFormat::Zip);
    }

    #[test]
    fn a_tar_container_is_recognised_by_its_magic_bytes() {
        // arrange
        let directory = TempDir::new("detect-tar");
        let path = directory.join("archive.tar");
        write_tar(&path, TarCompression::None);

        // act
        let format = detect_format(&path)
            .unwrap_or_else(|error| panic!("the format could not be detected: {error}"));

        // assert
        assert_eq!(format, ContainerFormat::Tar);
    }

    #[test]
    fn a_7z_container_is_recognised_by_its_magic_bytes() {
        // arrange
        let directory = TempDir::new("detect-sevenz");
        let path = directory.join("archive.7z");
        write_sevenz(&path);

        // act
        let format = detect_format(&path)
            .unwrap_or_else(|error| panic!("the format could not be detected: {error}"));

        // assert
        assert_eq!(format, ContainerFormat::SevenZ);
    }

    #[test]
    fn a_container_with_a_wrong_extension_is_recognised_by_its_content() {
        // WHY: the name of a file is chosen by whoever sends it. A ZIP
        //      container that is called ".tar" is still a ZIP container, and
        //      the panel has to show it as one.
        // arrange
        let directory = TempDir::new("detect-wrong-extension");
        let path = directory.join("archive.tar");
        write_zip(&path);

        // act
        let format = detect_format(&path)
            .unwrap_or_else(|error| panic!("the format could not be detected: {error}"));

        // assert
        assert_eq!(format, ContainerFormat::Zip);
    }

    #[test]
    fn a_compressed_tar_container_is_recognised_as_a_tar_container() {
        // WHY: FR-67 demands that a TAR container with GZip, BZip2, XZ or
        // Zstd can be opened. The detection has to know that a compressed
        // stream can carry a TAR container — otherwise `open_archive`
        // refuses every compressed TAR container, and the four compressions
        // of the adapter can never be reached.
        //
        //      This test states that requirement. It fails as long as
        //      `detect_format` knows nothing but the plain TAR marker.
        // arrange
        let directory = TempDir::new("detect-compressed-tar");
        let path = directory.join("archive.tar.gz");
        write_tar(&path, TarCompression::Gzip);

        // act
        let format = detect_format(&path);

        // assert
        assert!(
            matches!(&format, Ok(ContainerFormat::Tar)),
            "the compressed TAR container was not recognised: {format:?}"
        );
    }

    #[test]
    fn the_extension_of_the_file_does_not_decide_the_format() {
        // WHY: the extension is a hint that whoever sends the file chose;
        //      the magic bytes are the fact. A file that is called ".zip"
        //      but carries no container is therefore reported as an unknown
        //      format and not as a broken ZIP container.
        // arrange
        let directory = TempDir::new("detect-extension");
        let path = directory.write_file("holiday.zip", b"this is not a container at all");

        // act
        let format = detect_format(&path);

        // assert
        assert!(
            matches!(&format, Err(ArchiveError::Format { .. })),
            "{format:?}"
        );
    }

    #[test]
    fn a_file_that_is_no_container_is_an_error_and_not_a_panic() {
        // arrange
        let directory = TempDir::new("detect-error");
        let path = directory.write_file("notes.txt", b"this is not a container at all");

        // act
        let outcome =
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| detect_format(&path)));

        // assert
        let format = outcome
            .unwrap_or_else(|_| panic!("the detection panicked on a file that is no container"));
        assert!(
            matches!(&format, Err(ArchiveError::Format { .. })),
            "{format:?}"
        );
    }

    #[test]
    fn the_compression_of_a_tar_container_is_recognised_by_its_magic_bytes() {
        // arrange, act, assert
        for (compression, name) in [
            (TarCompression::None, "archive.tar"),
            (TarCompression::Gzip, "archive.tar.gz"),
            (TarCompression::BZip2, "archive.tar.bz2"),
            (TarCompression::Xz, "archive.tar.xz"),
            (TarCompression::Zstd, "archive.tar.zst"),
        ] {
            let directory = TempDir::new("detect-compression");
            let path = directory.join(name);
            write_tar(&path, compression);

            let detected = detect_tar_compression(&path)
                .unwrap_or_else(|error| panic!("the compression could not be detected: {error}"));

            assert_eq!(detected, compression, "{name}");
        }
    }

    #[test]
    fn open_archive_opens_a_container_of_every_format() {
        // arrange
        let directory = TempDir::new("detect-open");
        let zip = directory.join("archive.zip");
        let tar = directory.join("archive.tar");
        let sevenz = directory.join("archive.7z");
        write_zip(&zip);
        write_tar(&tar, TarCompression::None);
        write_sevenz(&sevenz);

        // act, assert
        for path in [zip, tar, sevenz] {
            let mut reader = open_archive(&path).unwrap_or_else(|error| {
                panic!("the container {path:?} could not be opened: {error}")
            });
            let entries = collect(reader.as_mut()).unwrap_or_else(|error| {
                panic!("the container {path:?} could not be read: {error}")
            });
            assert_eq!(entries.len(), 1, "{path:?}");
            assert_eq!(entries[0].content.as_deref(), Some(CONTENT), "{path:?}");
        }
    }
}
