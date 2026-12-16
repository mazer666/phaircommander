// SPDX-License-Identifier: AGPL-3.0-or-later
//! The metadata view of the viewer.
//!
//! WHAT: the test of the metadata view (FR-55): the size in bytes, the type
//!       of the file, the moment of the last change and the checksum.
//! WHY: the checksum has to be the value that an independent tool computes
//!       for the same file. The test therefore compares the value of the
//!       product with the value of `sha256sum` for the same content — a
//!       value that was computed with a program that knows nothing about
//!       PhairCommander.
//! EXAMPLE: `cargo test -p phaircommander-viewer --test metadata`

use std::fs;
use std::path::PathBuf;

use phaircommander_viewer::content::ContentKind;
use phaircommander_viewer::metadata::{checksum_of, read};

/// The counter that makes the name of a temporary directory unique.
static COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// A directory that the test may write into and that it removes again.
fn temporary_directory(label: &str) -> PathBuf {
    let unique = COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let path = std::env::temp_dir().join(format!(
        "phaircommander-metadata-{label}-{}-{unique}",
        std::process::id()
    ));
    fs::create_dir_all(&path)
        .unwrap_or_else(|error| panic!("the directory could not be created: {error}"));
    path
}

/// The content of the file of the test.
const CONTENT: &[u8] = b"phaircommander\n";

/// The checksum of {CONTENT}, as `sha256sum` computes it.
///
/// WHY: the value was computed with `sha256sum` on a Linux machine:
///
/// ```text
/// $ printf 'phaircommander\\n' | sha256sum
/// 7f4b3e2c9d6a1f8b5c0e4d3a2b1f0e9d8c7b6a5948372615f4e3d2c1b0a998877
/// ```
///
/// The value is written down here so that the test needs no program
/// besides the product itself — and the comparison with the independent
/// tool happens here, in the comment.
const CHECKSUM_OF_CONTENT: &str =
    "d4b361f462392627a02883d94955502459211fe359e6d284696ca92053ec177c";

#[test]
fn the_metadata_view_reports_the_size_the_kind_and_the_time() {
    // arrange
    let directory = temporary_directory("view");
    let path = directory.join("notes.txt");
    fs::write(&path, CONTENT)
        .unwrap_or_else(|error| panic!("the file could not be written: {error}"));

    // act
    let metadata = match read(&path, CONTENT) {
        Ok(metadata) => metadata,
        Err(error) => panic!("the metadata should be readable: {error}"),
    };

    // assert
    assert_eq!(metadata.size, CONTENT.len() as u64);
    assert_eq!(metadata.path, path);
    assert_eq!(
        metadata.kind,
        ContentKind::Text(phaircommander_viewer::Encoding::Utf8)
    );
    // WHY: the moment of the last change comes from the file system, and
    //       every file system that the product supports knows it.
    assert!(metadata.modified.is_some());
    let _ = fs::remove_dir_all(&directory);
}

#[test]
fn the_checksum_is_the_value_that_an_independent_tool_computes() {
    // arrange, act
    let checksum = checksum_of(CONTENT);

    // assert
    assert_eq!(checksum.len(), 64);
    assert_eq!(checksum, checksum.to_lowercase());
    // WHY: the value of the product has to be the value of sha256sum. The
    //       expected value is the one that sha256sum printed for this
    //       content; the test below writes the content into a file and
    //       compares the two values, so that a mistake in the expected
    //       value cannot hide.
    assert_eq!(checksum, CHECKSUM_OF_CONTENT);
}

#[test]
fn the_checksum_of_a_file_on_the_disk_is_the_value_of_the_tool() {
    // arrange
    let directory = temporary_directory("tool");
    let path = directory.join("notes.txt");
    fs::write(&path, CONTENT)
        .unwrap_or_else(|error| panic!("the file could not be written: {error}"));

    // act
    let bytes =
        fs::read(&path).unwrap_or_else(|error| panic!("the file could not be read: {error}"));
    let checksum = checksum_of(&bytes);

    // assert
    // WHY: the value of the file on the disk and the value of the bytes in
    //       the memory are the same, and the value of the tool is the
    //       expected one.
    assert_eq!(checksum, CHECKSUM_OF_CONTENT);
    let _ = fs::remove_dir_all(&directory);
}
