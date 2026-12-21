// SPDX-License-Identifier: AGPL-3.0-or-later
//! The formats that the viewer opens.
//!
//! WHAT: the kinds of files that the program opens ([`Capability`]) and the
//!       list of the entries for the about dialog ([`formats`]).
//! WHY: FR-60 asks the about dialog to name exactly the formats that the
//!       viewer implements — no more and no less. A list that is written by
//!       hand can lie; a list that comes from the enumerations of the
//!       crates cannot. The picture formats come from the enumeration of
//!       the pictures, and the kinds come from the enumeration below, so a
//!       new format that is not named is a gap that the test of the about
//!       dialog names.
//!
//! BOUNDARY: this module names what the program opens. It reads no file and
//!       it draws nothing — the drawing belongs to the interface crate. The
//!       container formats of the archive belong to the crate of the
//!       archives, and the composition root joins the two lists.
//!
//! EXAMPLE:
//! ```no_run
//! use phaircommander_viewer::formats::formats;
//!
//! for format in formats() {
//!     println!("{format}");
//! }
//! ```

use crate::image::ImageFormat;

/// The kinds of files that the program opens.
///
/// WHY: the kinds are the functions of the viewer — a text as a text, a file
///       as a table of bytes, a picture as a picture, the content of an
///       archive and the metadata of a file. The about dialog names them,
///       and the number of them is the number of the formats that the
///       program really supports (FR-60).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Capability {
    /// The file is shown as a text.
    Text,

    /// The file is shown as a table of bytes.
    Hex,

    /// The file is shown as a picture.
    Image,

    /// The content of an archive is shown.
    ///
    /// WHY: the container formats live in the crate of the archives, and the
    ///       viewer crate may not depend on a sibling crate. The kind is
    ///       named here, and the names of the containers come from the
    ///       enumeration of the archive crate.
    Archive,

    /// The file is shown as its metadata.
    Metadata,
}

impl Capability {
    /// Every kind of file that the program opens, in a stable order.
    ///
    /// EXAMPLE:
    /// ```no_run
    /// use phaircommander_viewer::formats::Capability;
    ///
    /// assert_eq!(Capability::all().len(), 5);
    /// ```
    pub const fn all() -> [Capability; 5] {
        [
            Capability::Text,
            Capability::Hex,
            Capability::Image,
            Capability::Archive,
            Capability::Metadata,
        ]
    }

    /// The name of the kind, as the user knows it.
    ///
    /// EXAMPLE:
    /// ```no_run
    /// use phaircommander_viewer::formats::Capability;
    ///
    /// assert_eq!(Capability::Text.name(), "Text");
    /// ```
    pub const fn name(&self) -> &'static str {
        match self {
            Capability::Text => "Text",
            Capability::Hex => "Hex",
            Capability::Image => "Image",
            Capability::Archive => "Archive",
            Capability::Metadata => "Metadata",
        }
    }

    /// The formats of the kind, as the user knows them.
    ///
    /// WHY: the pictures are six formats and not one, and a dialog that
    ///       names only the word "image" would hide what the viewer opens.
    ///       The archive carries no name here — the container formats live
    ///       in the crate of the archives.
    ///
    /// EXAMPLE:
    /// ```no_run
    /// use phaircommander_viewer::formats::Capability;
    ///
    /// assert!(Capability::Image.detail().contains("PNG"));
    /// ```
    pub fn detail(&self) -> String {
        match self {
            Capability::Image => {
                let names: Vec<&str> = ImageFormat::all()
                    .iter()
                    .map(|format| format.name())
                    .collect();
                names.join(", ")
            }
            _ => String::new(),
        }
    }
}

/// The entries of the about dialog, one for every kind of file.
///
/// WHY: the about dialog has to name the formats that the program
///       implements, and the number of the entries has to be the number of
///       the kinds (FR-60). The list comes from the enumeration, so it
///       cannot name a kind that does not exist.
///
/// EXAMPLE:
/// ```no_run
/// use phaircommander_viewer::formats::formats;
///
/// assert_eq!(formats().len(), 5);
/// ```
pub fn formats() -> Vec<String> {
    Capability::all()
        .iter()
        .map(|capability| {
            let detail = capability.detail();
            if detail.is_empty() {
                capability.name().to_string()
            } else {
                format!("{} ({detail})", capability.name())
            }
        })
        .collect()
}

#[cfg(test)]
// WHY: a test may fail loudly when its arrangement is wrong. The rule
//       that forbids a panic applies to the production code, and it is
//       enforced there.
mod tests {
    use super::*;

    #[test]
    fn the_list_names_every_kind() {
        // act
        let entries = formats();

        // assert
        assert_eq!(entries.len(), Capability::all().len());
        for capability in Capability::all() {
            assert!(
                entries
                    .iter()
                    .any(|entry| entry.starts_with(capability.name())),
                "the list does not name the kind {}",
                capability.name()
            );
        }
    }

    #[test]
    fn the_entry_of_the_pictures_names_every_picture_format() {
        // act
        let entries = formats();

        // assert
        let pictures = entries
            .iter()
            .find(|entry| entry.starts_with("Image"))
            .unwrap_or_else(|| panic!("the pictures should be named"));
        for format in ImageFormat::all() {
            assert!(
                pictures.contains(format.name()),
                "the entry {pictures:?} should name the format {}",
                format.name()
            );
        }
    }
}
