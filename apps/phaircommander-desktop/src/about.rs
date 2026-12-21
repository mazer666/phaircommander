// SPDX-License-Identifier: AGPL-3.0-or-later
//! The facts of the about dialog of the desktop build.
//!
//! WHAT: the facts that the about dialog shows ([`HostAboutFacts`]).
//! WHY: FR-60 asks the about dialog to name the formats that the
//!       application really opens. The names live in the crates that open
//!       the files, and this crate is the only one that sees the viewer
//!       crate and the archive crate at the same time. The facts therefore
//!       come from their enumerations and from nowhere else — a list that
//!       is written by hand can name a format that the application cannot
//!       open, and the user would read the lie.
//! BOUNDARY: this module reads no file and opens no archive. It asks the
//!       enumerations of the other crates what they know.
//!
//! EXAMPLE:
//! ```no_run
//! use phaircommander_desktop::about::HostAboutFacts;
//! use phaircommander_ui::about::AboutFacts;
//!
//! let facts = HostAboutFacts::new();
//! assert!(!facts.version().is_empty());
//! assert!(!facts.formats().is_empty());
//! ```

use phaircommander_ui::about::AboutFacts;
use phaircommander_viewer::formats::Capability;

/// The facts of the about dialog of the desktop build.
pub struct HostAboutFacts;

impl HostAboutFacts {
    /// The facts of the application.
    pub fn new() -> Self {
        Self
    }
}

impl Default for HostAboutFacts {
    /// The facts of the application.
    ///
    /// WHY: the facts carry no state of their own — they are the names of
    ///       the formats of the crates. The default implementation is the
    ///       one that reads them.
    fn default() -> Self {
        Self::new()
    }
}

impl AboutFacts for HostAboutFacts {
    fn version(&self) -> String {
        String::from(env!("CARGO_PKG_VERSION"))
    }

    fn formats(&self) -> Vec<String> {
        // WHY: the kinds come from the enumeration of the viewer, and the
        //       formats of the archive come from the enumeration of the
        //       archive crate. The list therefore names exactly the
        //       formats that the application opens, and it cannot name one
        //       that does not work (FR-60).
        Capability::all()
            .iter()
            .map(|capability| {
                let detail = match capability {
                    // WHY: the container formats live in the crate of the
                    //       archives, and the viewer crate may not depend
                    //       on a sibling crate. The composition root joins
                    //       the two enumerations.
                    Capability::Archive => {
                        phaircommander_archive::formats::container_formats().join(", ")
                    }
                    _ => capability.detail(),
                };
                if detail.is_empty() {
                    capability.name().to_string()
                } else {
                    format!("{} ({detail})", capability.name())
                }
            })
            .collect()
    }
}

#[cfg(test)]
// WHY: a test may fail loudly when its arrangement is wrong. The rule
//       that forbids a panic applies to the production code, and it is
//       enforced there.
mod tests {
    use super::*;

    #[test]
    fn the_facts_name_the_version_of_the_program() {
        // act
        let facts = HostAboutFacts::new();

        // assert
        assert_eq!(facts.version(), env!("CARGO_PKG_VERSION"));
    }

    #[test]
    fn the_facts_name_the_kinds_of_the_viewer_and_the_containers_of_the_archive() {
        // act
        let facts = HostAboutFacts::new();

        // assert
        assert_eq!(facts.formats().len(), Capability::all().len());
        for capability in Capability::all() {
            assert!(
                facts
                    .formats()
                    .iter()
                    .any(|line| line.starts_with(capability.name())),
                "the facts do not name the kind {}",
                capability.name()
            );
        }
    }
}
