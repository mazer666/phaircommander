// SPDX-License-Identifier: AGPL-3.0-or-later
//! The formats of the images that the viewer shows.
//!
//! WHAT: the test opens one file per format and checks that the viewer
//!       recognises the format, reads the size of the picture and hands it
//!       to the drawing as a picture.
//! WHY: FR-53 names a test per format. A format that no test opens is a
//!       format that nobody has checked — the viewer would show the picture
//!       as a heap of bytes, and the user would think the file is broken.
//! EXAMPLE:
//! ```
//! use phaircommander_viewer::content::ContentKind;
//! use phaircommander_viewer::image::ImageFormat;
//!
//! assert_eq!(ContentKind::of(b"hello"), ContentKind::Text(phaircommander_viewer::Encoding::Utf8));
//! ```

use phaircommander_viewer::content::ContentKind;
use phaircommander_viewer::image::{ImageDimensions, ImageFormat};
use std::path::PathBuf;

/// The folder with the pictures of the test.
fn fixtures() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures")
}

/// Reads the bytes of a picture of the test.
fn bytes_of(datei: &str) -> Vec<u8> {
    let pfad = fixtures().join(datei);
    std::fs::read(&pfad)
        .unwrap_or_else(|fehler| panic!("the picture {pfad:?} could not be read: {fehler}"))
}

/// Every format of the acceptance is opened and checked.
#[test]
fn image_formats() {
    // act, assert
    // WHY: the criterion names one file per format: PNG, JPEG, GIF, WebP,
    //       BMP and TIFF. The pictures carry the size seven by five.
    let erwartet = [
        ("sample.png", ImageFormat::Png),
        ("sample.jpg", ImageFormat::Jpeg),
        ("sample.gif", ImageFormat::Gif),
        ("sample.bmp", ImageFormat::Bmp),
        ("sample.webp", ImageFormat::WebP),
        ("sample.tiff", ImageFormat::Tiff),
    ];

    for (datei, format) in erwartet {
        let bytes = bytes_of(datei);

        assert_eq!(
            ImageFormat::detect(&bytes),
            Some(format),
            "the format of {datei} should be recognised"
        );

        assert_eq!(
            format.dimensions(&bytes),
            Some(ImageDimensions {
                width: 7,
                height: 5,
            }),
            "the size of {datei} should be read"
        );

        // WHY: the drawing receives the file as a picture — that is the
        //       way the viewer shows it.
        assert_eq!(
            ContentKind::of(&bytes),
            ContentKind::Image(format),
            "the file {datei} should be a picture"
        );
    }
}

/// A file that is no picture has no size.
#[test]
fn a_file_that_is_no_picture_has_no_size() {
    // act, assert
    assert_eq!(ImageFormat::detect(b"hello, world"), None);
    assert_eq!(ImageFormat::Png.dimensions(b"hello, world"), None);
    // WHY: a picture whose head is cut off cannot be measured — a guess
    //       would be wrong.
    assert_eq!(ImageFormat::Png.dimensions(&[0x89, 0x50, 0x4E, 0x47]), None);
}
