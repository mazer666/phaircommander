// SPDX-License-Identifier: AGPL-3.0-or-later
//! The acceptance of the archive as a virtual directory.
//!
//! WHAT: the test writes an archive, lists its entries and compares the
//!       bytes of the archive before and after the listing.
//! WHY: the criterion AC-M1-37 of the acceptance names this test. An
//!       archive behaves in the file browser like a directory that holds
//!       its entries (FR-65), and the listing of an archive must not
//!       change the archive: a file that is opened, read and closed again
//!       has to be the same file afterwards.
//! EXAMPLE:
//! cargo test -p phaircommander-archive --test archive_is_a_virtual_directory -- --exact

use std::fs;
use std::io::{Cursor, Read};
use std::path::{Path, PathBuf};

use phaircommander_archive::formats::zip::ZipArchiveWriter;
use phaircommander_archive::formats::{ArchiveWriter, open_archive};
use phaircommander_archive::{ArchiveEntry, EntryVisitor, VisitDecision};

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
            "phaircommander-archive-virtual-{label}-{}",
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

/// Writes an archive with one entry and returns its path.
fn write_archive(path: &Path) {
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

#[test]
fn the_archive_lists_its_entries_and_stays_the_same_file() {
    // arrange
    let directory = TempDir::new("listing");
    let path = directory.join("archive.zip");
    write_archive(&path);
    let before =
        fs::read(&path).unwrap_or_else(|error| panic!("the archive could not be read: {error}"));

    // act
    let mut reader = open_archive(&path)
        .unwrap_or_else(|error| panic!("the archive could not be opened: {error}"));
    let mut collector = Collector::default();
    reader
        .for_each_entry(&mut collector)
        .unwrap_or_else(|error| panic!("the archive could not be read: {error}"));
    let after =
        fs::read(&path).unwrap_or_else(|error| panic!("the archive could not be read: {error}"));

    // assert
    // WHY: the archive behaves like a directory: it holds one entry with
    //       a name and a size, and the archive itself carries a date like
    //       every other file of the file list.
    assert_eq!(collector.entries.len(), 1);
    assert_eq!(collector.entries[0].name, ENTRY_NAME);
    assert_eq!(collector.entries[0].size, CONTENT.len() as u64);
    let metadata = fs::metadata(&path)
        .unwrap_or_else(|error| panic!("the archive could not be read: {error}"));
    assert!(metadata.modified().is_ok());
    // WHY: the listing reads the archive and changes nothing.
    assert_eq!(before, after);
}

#[test]
fn the_content_of_an_entry_is_read_without_extracting_the_archive() {
    // arrange
    let directory = TempDir::new("content");
    let path = directory.join("archive.zip");
    write_archive(&path);
    let before =
        fs::read(&path).unwrap_or_else(|error| panic!("the archive could not be read: {error}"));

    // act
    let mut reader = open_archive(&path)
        .unwrap_or_else(|error| panic!("the archive could not be opened: {error}"));
    let mut collector = Collector::default();
    reader
        .for_each_entry(&mut collector)
        .unwrap_or_else(|error| panic!("the archive could not be read: {error}"));

    // assert
    // WHY: the entry is read out of the archive, and the archive on the
    //       disk is the same file afterwards — nothing was extracted.
    assert_eq!(collector.contents, vec![CONTENT.to_vec()]);
    let after =
        fs::read(&path).unwrap_or_else(|error| panic!("the archive could not be read: {error}"));
    assert_eq!(before, after);
}
