// SPDX-License-Identifier: AGPL-3.0-or-later
//! The acceptance of the formats of an archive.
//!
//! WHAT: the test writes an archive in every format of the specification,
//!       reads it again and compares the content of the entry with the
//!       content that was written.
//! WHY: the criterion AC-M1-39 of the acceptance names this test. The
//!       formats of FR-67 are ZIP, TAR, TAR.GZ, TAR.BZ2, TAR.XZ, TAR.ZST
//!       and 7z, and a format that cannot be read back is a format the
//!       product cannot open.
//! EXAMPLE:
//! cargo test -p phaircommander-archive --test archive_formats -- --exact

use std::fs;
use std::io::{Cursor, Read};
use std::path::{Path, PathBuf};

use phaircommander_archive::formats::sevenz::SevenZArchiveWriter;
use phaircommander_archive::formats::tar::TarArchiveWriter;
use phaircommander_archive::formats::zip::ZipArchiveWriter;
use phaircommander_archive::formats::{ArchiveWriter, TarCompression, detect_format, open_archive};
use phaircommander_archive::{ArchiveEntry, EntryKind, EntryVisitor, VisitDecision};

/// The content of the entry of the test.
const CONTENT: &[u8] = b"the content of the entry";

/// The name of the entry of the test.
const ENTRY_NAME: &str = "notes.txt";

/// A temporary directory that removes itself when it goes out of scope.
struct TempDir {
    root: PathBuf,
}

impl TempDir {
    /// Creates a temporary directory whose name carries the process.
    fn new(label: &str) -> Self {
        let root = std::env::temp_dir().join(format!(
            "phaircommander-archive-formats-{label}-{}",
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
    ) -> Result<VisitDecision, phaircommander_archive::ArchiveError> {
        let mut buffer = Vec::new();
        if let Some(content) = content {
            content
                .read_to_end(&mut buffer)
                .map_err(|source| phaircommander_archive::ArchiveError::io("the entry", source))?;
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

/// The name of the format of the archive at the path.
fn format_of(path: &Path) -> String {
    let format = detect_format(path)
        .unwrap_or_else(|error| panic!("the format of {path:?} could not be detected: {error}"));
    format!("{format:?}")
}

/// Writes an archive of the given format and returns the path.
fn write_archive(path: &Path, format: &str) {
    match format {
        "zip" => {
            let mut writer = ZipArchiveWriter::create(path)
                .unwrap_or_else(|error| panic!("the archive could not be created: {error}"));
            writer
                .add_file(
                    ENTRY_NAME,
                    CONTENT.len() as u64,
                    &mut Cursor::new(CONTENT.to_vec()),
                )
                .unwrap_or_else(|error| panic!("the entry could not be added: {error}"));
            Box::new(writer)
                .finish()
                .unwrap_or_else(|error| panic!("the archive could not be finished: {error}"));
        }
        "tar" | "tar-gzip" | "tar-bzip2" | "tar-xz" | "tar-zstd" => {
            let compression = match format {
                "tar" => TarCompression::None,
                "tar-gzip" => TarCompression::Gzip,
                "tar-bzip2" => TarCompression::BZip2,
                "tar-xz" => TarCompression::Xz,
                _ => TarCompression::Zstd,
            };
            let mut writer = TarArchiveWriter::create(path, compression)
                .unwrap_or_else(|error| panic!("the archive could not be created: {error}"));
            writer
                .add_file(
                    ENTRY_NAME,
                    CONTENT.len() as u64,
                    &mut Cursor::new(CONTENT.to_vec()),
                )
                .unwrap_or_else(|error| panic!("the entry could not be added: {error}"));
            Box::new(writer)
                .finish()
                .unwrap_or_else(|error| panic!("the archive could not be finished: {error}"));
        }
        "7z" => {
            let mut writer = SevenZArchiveWriter::create(path)
                .unwrap_or_else(|error| panic!("the archive could not be created: {error}"));
            writer
                .add_file(
                    ENTRY_NAME,
                    CONTENT.len() as u64,
                    &mut Cursor::new(CONTENT.to_vec()),
                )
                .unwrap_or_else(|error| panic!("the entry could not be added: {error}"));
            Box::new(writer)
                .finish()
                .unwrap_or_else(|error| panic!("the archive could not be finished: {error}"));
        }
        other => panic!("the format {other} is not known to the test"),
    }
}

/// The formats of the specification.
const FORMATS: [&str; 7] = [
    "zip",
    "tar",
    "tar-gzip",
    "tar-bzip2",
    "tar-xz",
    "tar-zstd",
    "7z",
];

#[test]
fn every_format_of_the_specification_is_read_and_written() {
    // arrange
    let directory = TempDir::new("formats");

    for format in FORMATS {
        // arrange
        let path = directory.join(&format!("archive-{format}.bin"));

        // act
        write_archive(&path, format);
        let detected = format_of(&path);
        let (names, contents) = read_archive(&path);

        // assert
        // WHY: the round trip. The archive that the crate wrote is read
        //       again, and the content of the entry is the content that was
        //       written.
        assert_eq!(names, vec![ENTRY_NAME.to_string()], "the format {format}");
        assert_eq!(contents, vec![CONTENT.to_vec()], "the format {format}");
        assert!(!detected.is_empty(), "the format {format} was not detected");
    }
}

#[test]
fn an_entry_of_an_archive_is_a_file() {
    // arrange
    let directory = TempDir::new("kind");
    let path = directory.join("archive.zip");

    // act
    write_archive(&path, "zip");
    let mut reader = open_archive(&path)
        .unwrap_or_else(|error| panic!("the archive could not be opened: {error}"));
    let mut collector = Collector::default();
    reader
        .for_each_entry(&mut collector)
        .unwrap_or_else(|error| panic!("the archive could not be read: {error}"));

    // assert
    assert_eq!(collector.entries[0].kind, EntryKind::File);
    assert_eq!(collector.entries[0].size, CONTENT.len() as u64);
}
