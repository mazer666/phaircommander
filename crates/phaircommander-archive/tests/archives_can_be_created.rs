// SPDX-License-Identifier: AGPL-3.0-or-later
//! The archives that the crate writes.
//!
//! WHAT: the test writes an archive in every format that the crate can
//!       write, reads it again and compares the entries and their content
//!       with what was written. The second part writes a ZIP file with a
//!       password and proves that the reader refuses it instead of handing
//!       out something that is not the content.
//! WHY: the criterion AC-M1-40 of the acceptance names this test. A format
//!       that cannot be read back is a format the product cannot open, and
//!       an encrypted archive that is read as if it were plain is worse:
//!       the user would see a file that is not there (FR-68).
//! EXAMPLE:
//! cargo test -p phaircommander-archive --test archives_can_be_created -- --exact

use std::fs;
use std::io::{Cursor, Read};
use std::path::{Path, PathBuf};

use phaircommander_archive::formats::sevenz::SevenZArchiveWriter;
use phaircommander_archive::formats::tar::TarArchiveWriter;
use phaircommander_archive::formats::zip::ZipArchiveWriter;
use phaircommander_archive::formats::{ArchiveWriter, TarCompression, open_archive};
use phaircommander_archive::{ArchiveEntry, ArchiveError, EntryVisitor, VisitDecision};

/// The content of the first entry.
const FIRST: &[u8] = b"the content of the first entry";

/// The content of the second entry.
const SECOND: &[u8] = b"the content of the second entry";

/// The names of the two entries of the archive.
const NAMES: [&str; 2] = ["notes.txt", "photos/image.png"];

/// The password of the encrypted archive.
const PASSWORD: &str = "the-password-of-the-test";

/// A temporary directory that removes itself when it goes out of scope.
struct TempDir {
    root: PathBuf,
}

impl TempDir {
    /// Creates a temporary directory whose name carries the process.
    fn new(label: &str) -> Self {
        let root = std::env::temp_dir().join(format!(
            "phaircommander-archives-created-{label}-{}",
            std::process::id()
        ));
        fs::create_dir_all(&root).unwrap_or_else(|error| {
            panic!("the temporary directory {root:?} could not be created: {error}")
        });
        Self { root }
    }

    /// Returns the path of a file in the temporary directory.
    fn join(&self, name: &str) -> PathBuf {
        self.root.join(name)
    }
}

impl Drop for TempDir {
    /// Removes the directory and everything in it.
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

/// The visitor that collects the entries of an archive and their content.
#[derive(Default)]
struct Collector {
    entries: Vec<ArchiveEntry>,
    contents: Vec<Vec<u8>>,
}

impl EntryVisitor for Collector {
    fn visit(
        &mut self,
        entry: &ArchiveEntry,
        content: Option<&mut dyn Read>,
    ) -> Result<VisitDecision, ArchiveError> {
        let mut buffer = Vec::new();
        if let Some(content) = content {
            content
                .read_to_end(&mut buffer)
                .map_err(|source| ArchiveError::io("the entry", source))?;
        }
        self.contents.push(buffer);
        self.entries.push(entry.clone());
        Ok(VisitDecision::Continue)
    }
}

/// The names of the entries and their content of the archive at the path.
fn read_archive(path: &Path) -> (Vec<String>, Vec<Vec<u8>>) {
    let mut reader = open_archive(path)
        .unwrap_or_else(|error| panic!("the archive {path:?} could not be opened: {error}"));
    let mut collector = Collector::default();
    reader
        .for_each_entry(&mut collector)
        .unwrap_or_else(|error| panic!("the archive {path:?} could not be read: {error}"));
    let names = collector
        .entries
        .iter()
        .map(|entry| entry.name.clone())
        .collect();
    (names, collector.contents)
}

/// Writes the two entries into the writer.
fn fill(writer: &mut dyn ArchiveWriter) {
    writer
        .add_file(
            NAMES[0],
            FIRST.len() as u64,
            &mut Cursor::new(FIRST.to_vec()),
        )
        .unwrap_or_else(|error| panic!("the entry could not be added: {error}"));
    writer
        .add_file(
            NAMES[1],
            SECOND.len() as u64,
            &mut Cursor::new(SECOND.to_vec()),
        )
        .unwrap_or_else(|error| panic!("the entry could not be added: {error}"));
}

/// The archive of the ZIP format.
fn write_zip(path: &Path) {
    let mut writer = ZipArchiveWriter::create(path)
        .unwrap_or_else(|error| panic!("the archive could not be created: {error}"));
    fill(&mut writer);
    Box::new(writer)
        .finish()
        .unwrap_or_else(|error| panic!("the archive could not be finished: {error}"));
}

/// The archive of the TAR format.
fn write_tar(path: &Path) {
    let mut writer = TarArchiveWriter::create(path, TarCompression::None)
        .unwrap_or_else(|error| panic!("the archive could not be created: {error}"));
    fill(&mut writer);
    Box::new(writer)
        .finish()
        .unwrap_or_else(|error| panic!("the archive could not be finished: {error}"));
}

/// The archive of the 7z format.
fn write_sevenz(path: &Path) {
    let mut writer = SevenZArchiveWriter::create(path)
        .unwrap_or_else(|error| panic!("the archive could not be created: {error}"));
    fill(&mut writer);
    Box::new(writer)
        .finish()
        .unwrap_or_else(|error| panic!("the archive could not be finished: {error}"));
}

/// The archive of the ZIP format with a password.
fn write_encrypted_zip(path: &Path) {
    let file = fs::File::create(path)
        .unwrap_or_else(|error| panic!("the archive could not be created: {error}"));
    let mut writer = zip::ZipWriter::new(file);
    let options = zip::write::FileOptions::<()>::default()
        .compression_method(zip::CompressionMethod::Stored)
        .with_aes_encryption(zip::AesMode::Aes256, PASSWORD);
    writer
        .start_file(NAMES[0], options)
        .unwrap_or_else(|error| panic!("the entry could not be started: {error}"));
    use std::io::Write;
    writer
        .write_all(FIRST)
        .unwrap_or_else(|error| panic!("the entry could not be written: {error}"));
    writer
        .finish()
        .unwrap_or_else(|error| panic!("the archive could not be finished: {error}"));
}

#[test]
fn an_archive_that_the_crate_wrote_can_be_read_again() {
    // arrange
    let directory = TempDir::new("plain");

    // act
    write_zip(&directory.join("archive.zip"));
    write_tar(&directory.join("archive.tar"));
    write_sevenz(&directory.join("archive.7z"));

    // assert
    for name in ["archive.zip", "archive.tar", "archive.7z"] {
        let (names, contents) = read_archive(&directory.join(name));
        assert_eq!(
            names,
            NAMES.to_vec(),
            "the archive {name} should hold the two entries that were written"
        );
        assert_eq!(
            contents,
            vec![FIRST.to_vec(), SECOND.to_vec()],
            "the archive {name} should hold the content that was written"
        );
    }
}

#[test]
fn an_encrypted_archive_cannot_be_read_without_the_password() {
    // arrange
    let directory = TempDir::new("encrypted");
    let path = directory.join("encrypted.zip");
    write_encrypted_zip(&path);

    // act
    let outcome = open_archive(&path).and_then(|mut reader| {
        let mut collector = Collector::default();
        reader.for_each_entry(&mut collector)
    });

    // assert
    assert!(
        outcome.is_err(),
        "the reader should refuse an archive that carries a password"
    );

    // WHY: the refusal is a refusal and not a wrong content: nothing of the
    //       entry came out of the archive.
    let error = outcome
        .err()
        .unwrap_or_else(|| panic!("the reader should refuse"));
    assert!(
        !error.to_string().is_empty(),
        "the refusal should name the reason"
    );
}
