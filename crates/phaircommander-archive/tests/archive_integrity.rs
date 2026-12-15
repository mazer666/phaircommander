// SPDX-License-Identifier: AGPL-3.0-or-later
//! The acceptance of the integrity check of an archive.
//!
//! WHAT: the test writes an archive, checks it, damages one entry and
//!       checks it again. It proves that the check of an intact archive
//!       reports nothing and that the check of a damaged archive names the
//!       entry that differs.
//! WHY: the criterion AC-M2-16 of the acceptance names this test. The
//!       check of the integrity of an archive (FR-71) is the answer to the
//!       question a user asks before they trust a file that came from
//!       somewhere else — and a check that stays green on a damaged archive
//!       would promise more than it knows.
//!
//!       The archive is written with the method "stored" — without a
//!       compression — so that the content of the entry lies in the file as
//!       it is. The damage of the test therefore falls into the content and
//!       not into a compressed stream.
//! EXAMPLE:
//! cargo test -p phaircommander-archive --test archive_integrity -- --exact

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

use phaircommander_archive::{IntegrityState, verify_archive};

/// The content of the entry that the test damages.
const CONTENT: &[u8] = b"the content of the entry";

/// The name of the entry that the test damages.
const ENTRY_NAME: &str = "notes.txt";

/// A temporary directory that removes itself when it goes out of scope.
struct TempDir {
    root: PathBuf,
}

impl TempDir {
    /// Creates a temporary directory whose name carries the process.
    fn new(label: &str) -> Self {
        let root = std::env::temp_dir().join(format!(
            "phaircommander-archive-integrity-{label}-{}",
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

/// Writes an archive with one entry and returns its path.
///
/// WHY: the container crate writes the archive with a compression, and the
///       content of the entry would not lie in the file as it is. The test
///       damages the content, so the archive is written without a
///       compression.
fn write_archive(path: &Path) {
    let file = fs::File::create(path)
        .unwrap_or_else(|error| panic!("the archive {path:?} could not be created: {error}"));
    let mut writer = ZipWriter::new(file);
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
    writer
        .start_file(ENTRY_NAME, options)
        .unwrap_or_else(|error| panic!("the entry could not be started: {error}"));
    writer
        .write_all(CONTENT)
        .unwrap_or_else(|error| panic!("the entry could not be written: {error}"));
    writer
        .finish()
        .unwrap_or_else(|error| panic!("the archive {path:?} could not be finished: {error}"));
}

/// Damages the content of the entry of the archive.
///
/// WHY: the damage has to change the content and not the name of the
///       entry, so that the check finds the entry that differs and not a
///       name that is unknown. The checksum that the container stores stays
///       the one of the original content — that is what makes the check
///       report a difference.
fn damage_entry(path: &Path) {
    let mut data = fs::read(path)
        .unwrap_or_else(|error| panic!("the archive {path:?} could not be read: {error}"));
    let position = data
        .windows(CONTENT.len())
        .position(|window| window == CONTENT)
        .unwrap_or_else(|| panic!("the content of the entry was not found in {path:?}"));
    data[position] = b'X';
    fs::write(path, &data)
        .unwrap_or_else(|error| panic!("the archive {path:?} could not be written: {error}"));
}

#[test]
fn an_intact_archive_reports_no_error_and_a_damaged_one_names_the_entry() {
    // arrange
    let directory = TempDir::new("intact");
    let path = directory.join("intact.zip");
    write_archive(&path);

    // act
    let report = verify_archive(&path)
        .unwrap_or_else(|error| panic!("the archive could not be checked: {error}"));

    // assert
    assert!(
        report.is_intact(),
        "the intact archive was reported as damaged: {report:?}"
    );
    assert!(report.failed().is_empty());
    assert_eq!(report.verified(), 1);
    assert!(matches!(
        report.entries()[0].state,
        IntegrityState::Verified
    ));

    // arrange — the entry of the archive is damaged
    damage_entry(&path);

    // act
    let report = verify_archive(&path)
        .unwrap_or_else(|error| panic!("the archive could not be checked: {error}"));

    // assert
    assert!(
        !report.is_intact(),
        "the damaged archive was reported as intact: {report:?}"
    );
    assert_eq!(report.failed().len(), 1);
    let failed = report.failed()[0];
    assert_eq!(failed.name, ENTRY_NAME);
    assert!(
        matches!(failed.state, IntegrityState::Mismatch { .. }),
        "the damaged entry was not reported as a mismatch: {failed:?}"
    );
}

#[test]
fn the_state_of_an_entry_is_reported_as_a_word() {
    // arrange
    let directory = TempDir::new("word");
    let path = directory.join("word.zip");
    write_archive(&path);

    // act
    let report = verify_archive(&path)
        .unwrap_or_else(|error| panic!("the archive could not be checked: {error}"));

    // assert
    assert_eq!(report.entries()[0].state.as_str(), "verified");
    assert_eq!(IntegrityState::NoChecksum.as_str(), "no-checksum");
    assert_eq!(
        IntegrityState::Mismatch {
            expected: 1,
            found: 2
        }
        .as_str(),
        "mismatch"
    );
}
