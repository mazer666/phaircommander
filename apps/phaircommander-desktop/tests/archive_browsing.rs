// SPDX-License-Identifier: AGPL-3.0-or-later
//! The browsing of an archive.
//!
//! WHAT: the proof of the criterion AC-M1-34 — the entries of an archive
//!       are listed, a single entry is taken out of it, and the archive on
//!       the disk stays the way it was.
//! WHY: the user looks into an archive before he takes anything out of it.
//!       The browsing may not change the archive, and the extraction may
//!       not write more than the entry that was named (FR-54).
//! BOUNDARY: the test builds an archive of its own, browses it and takes
//!       one entry out of it. It touches nothing but the directory of the
//!       test.
//!
//! EXAMPLE:
//! ```
//! cargo test -p phaircommander-desktop --test archive_browsing -- --exact
//! ```

use std::io::Cursor;
use std::path::{Path, PathBuf};

use phaircommander_archive::formats::ArchiveWriter;
use phaircommander_archive::formats::zip::ZipArchiveWriter;
use phaircommander_archive::{ExtractionOptions, extract_entry};
use phaircommander_desktop::archive::list_entries;

/// The content of the entry that the test takes out of the archive.
const CONTENT: &[u8] = b"the first line of the notes\n";

/// The entries of the archive of the test.
const ENTRIES: [&str; 3] = ["notes.txt", "photos/image.png", "readme.md"];

#[test]
fn the_entries_of_an_archive_are_listed_and_one_is_taken_out() {
    // arrange
    let directory = directory_of_the_test();
    let archive = directory.join("holiday.zip");
    write_the_archive(&archive);

    let before = std::fs::read(&archive)
        .unwrap_or_else(|error| panic!("the archive should be read: {error}"));

    // act
    let entries = list_entries(&archive);

    // assert
    let names: Vec<&str> = entries.iter().map(|entry| entry.name.as_str()).collect();
    assert_eq!(
        names,
        ENTRIES.to_vec(),
        "the viewer should list the three entries of the archive"
    );

    // act
    let destination = directory.join("taken-out");
    let report = extract_entry(
        &archive,
        "notes.txt",
        &destination,
        &ExtractionOptions::default(),
    )
    .unwrap_or_else(|error| panic!("the entry should be taken out: {error}"));

    // assert
    assert_eq!(
        report.written_entries, 1,
        "only the entry that was named should be written"
    );
    let taken = destination.join("notes.txt");
    let content =
        std::fs::read(&taken).unwrap_or_else(|error| panic!("the entry should be read: {error}"));
    assert_eq!(
        content, CONTENT,
        "the content of the entry should be the content that was written"
    );

    // WHY: the browsing may not change the archive on the disk.
    let after = std::fs::read(&archive)
        .unwrap_or_else(|error| panic!("the archive should be read: {error}"));
    assert_eq!(
        before, after,
        "the browsing should not change the archive on the disk"
    );

    let _ = std::fs::remove_dir_all(&directory);
}

/// Writes the archive of the test.
///
/// WHY: the archive has to hold three entries, and it has to be a real
///       container — the browsing of the test has to read the format and
///       not a list of names.
fn write_the_archive(path: &Path) {
    let mut writer = ZipArchiveWriter::create(path)
        .unwrap_or_else(|error| panic!("the archive should be created: {error}"));
    writer
        .add_file("notes.txt", CONTENT.len() as u64, &mut Cursor::new(CONTENT))
        .unwrap_or_else(|error| panic!("the entry should be written: {error}"));
    writer
        .add_file("photos/image.png", 3, &mut Cursor::new(b"png"))
        .unwrap_or_else(|error| panic!("the entry should be written: {error}"));
    writer
        .add_file("readme.md", 5, &mut Cursor::new(b"readm"))
        .unwrap_or_else(|error| panic!("the entry should be written: {error}"));
    Box::new(writer)
        .finish()
        .unwrap_or_else(|error| panic!("the archive should be finished: {error}"));
}

/// The directory of the test.
///
/// WHY: the directory has a name of its own, so that two runs of the test
///       do not write into the same place.
fn directory_of_the_test() -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|moment| moment.as_nanos())
        .unwrap_or_default();
    let directory = std::env::temp_dir().join(format!(
        "phaircommander-archive-browsing-{}-{nanos}",
        std::process::id()
    ));
    std::fs::create_dir_all(&directory)
        .unwrap_or_else(|error| panic!("the directory should be created: {error}"));
    directory
}
