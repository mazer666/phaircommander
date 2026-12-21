// SPDX-License-Identifier: AGPL-3.0-or-later
//! The about dialog of the work surface.
//!
//! WHAT: the facts that the dialog shows ([`AboutFacts`]) and the state of
//!       the dialog ([`AboutDialog`]).
//! WHY: FR-60 asks the about dialog to name the formats that the
//!       application really opens. A format that the dialog names and the
//!       application cannot open is a lie that the user reads, and a format
//!       that the dialog does not name is a capability the user never learns
//!       of. The names therefore come from the enumerations of the crates
//!       that open the files — the composition root hands the facts over,
//!       and the dialog writes no name of its own.
//! BOUNDARY: this module holds the state of the dialog and the names it
//!       shows. It opens no file and it knows no format of its own.
//!
//! EXAMPLE:
//! ```no_run
//! use phaircommander_ui::about::{AboutDialog, AboutFacts};
//!
//! # struct Facts;
//! # impl AboutFacts for Facts {
//! #     fn version(&self) -> String { String::from("0.1.0") }
//! #     fn formats(&self) -> Vec<String> { vec![String::from("Text")] }
//! # }
//! let dialog = AboutDialog::of(&Facts);
//! assert!(dialog.is_open());
//! assert_eq!(dialog.version(), "0.1.0");
//! ```

pub(crate) mod draw;

/// The facts that the about dialog shows.
///
/// WHY: the formats live in the crates that open the files, and the
///       interface crate may not depend on a sibling crate. The facts are
///       therefore a contract that the composition root fills — the same
///       arrangement as the engine of the rename and the source of the
///       preview.
pub trait AboutFacts {
    /// The version of the application.
    fn version(&self) -> String;

    /// The entries of the list of the formats, one for every kind of file
    /// that the application opens.
    ///
    /// WHY: the entry names the kind and, in parentheses, the formats of
    ///       that kind — "Image (PNG, JPEG, …)". The names come from the
    ///       enumerations of the crates, so that the dialog cannot name a
    ///       format that the application cannot open.
    fn formats(&self) -> Vec<String>;
}

/// The state of the about dialog.
///
/// WHY: the dialog is a window above the surface. It holds the facts that
///       it shows and whether it is open; the shell opens it and closes it.
#[derive(Debug, Clone)]
pub struct AboutDialog {
    version: String,
    formats: Vec<String>,
    open: bool,
}

impl AboutDialog {
    /// The dialog with the facts of the application.
    ///
    /// WHY: the dialog takes a snapshot of the facts. The names of the
    ///       formats are read once, when the dialog opens, and the frame
    ///       that draws the dialog never asks the crates of the formats
    ///       again — a dialog that changes its content while the user reads
    ///       it is a dialog that lies.
    ///
    /// EXAMPLE:
    /// ```no_run
    /// use phaircommander_ui::about::{AboutDialog, AboutFacts};
    ///
    /// # struct Facts;
    /// # impl AboutFacts for Facts {
    /// #     fn version(&self) -> String { String::from("0.1.0") }
    /// #     fn formats(&self) -> Vec<String> { vec![String::from("Text")] }
    /// # }
    /// let dialog = AboutDialog::of(&Facts);
    /// assert_eq!(dialog.formats(), ["Text"]);
    /// assert_eq!(dialog.count(), 1);
    /// ```
    pub fn of(facts: &dyn AboutFacts) -> Self {
        Self {
            version: facts.version(),
            formats: facts.formats(),
            open: true,
        }
    }

    /// The version of the application.
    pub fn version(&self) -> &str {
        &self.version
    }

    /// The entries of the list of the formats.
    pub fn formats(&self) -> &[String] {
        &self.formats
    }

    /// The number of the formats that the application opens.
    ///
    /// WHY: the criterion of the acceptance asks the dialog to state the
    ///       number of the formats that are really supported. The number is
    ///       the length of the list, and the list comes from the
    ///       enumerations of the crates.
    pub fn count(&self) -> usize {
        self.formats.len()
    }

    /// Whether the dialog is open.
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Opens the dialog.
    pub fn open(&mut self) {
        self.open = true;
    }

    /// Closes the dialog.
    pub fn close(&mut self) {
        self.open = false;
    }
}

#[cfg(test)]
// WHY: a test may fail loudly when its arrangement is wrong. The rule
//       that forbids a panic applies to the production code, and it is
//       enforced there.
mod tests {
    use super::*;

    /// The facts of a program that knows two kinds of file.
    struct Facts;

    impl AboutFacts for Facts {
        fn version(&self) -> String {
            String::from("0.1.0")
        }

        fn formats(&self) -> Vec<String> {
            vec![String::from("Text"), String::from("Hex")]
        }
    }

    #[test]
    fn the_dialog_takes_the_facts_of_the_application() {
        // act
        let dialog = AboutDialog::of(&Facts);

        // assert
        assert_eq!(dialog.version(), "0.1.0");
        assert_eq!(dialog.formats().len(), 2);
        assert_eq!(dialog.count(), 2);
    }

    #[test]
    fn the_dialog_opens_and_closes() {
        // arrange
        let mut dialog = AboutDialog::of(&Facts);

        // act
        dialog.close();
        let closed = !dialog.is_open();
        dialog.open();

        // assert
        assert!(closed);
        assert!(dialog.is_open());
    }
}
