// SPDX-License-Identifier: AGPL-3.0-or-later
//! The about dialog of the shell.
//!
//! WHAT: the shell with the facts of the dialog (`with_about_facts`), the
//!       opening of the dialog (`open_about_dialog`), the dialog itself
//!       (`about_dialog`) and the drawing of the dialog
//!       (`draw_about_dialog`).
//! WHY: the dialog is a part of the surface and not a window of the system:
//!       it is drawn with the colours and the texts of the program, and it
//!       names the formats that the application really opens (FR-60). The
//!       facts come from the composition root, because the names of the
//!       formats live in the crates that open the files.
//! BOUNDARY: this module opens and closes the dialog and draws it. It names
//!       no format of its own.
//!
//! EXAMPLE:
//! ```no_run
//! use phaircommander_ui::app::WorkSurfaceApp;
//! use phaircommander_ui::surface::WorkSurface;
//! use std::path::PathBuf;
//!
//! # struct Empty;
//! # impl phaircommander_ui::i18n::Catalogue for Empty {
//! #     fn lookup_with(&self, _key: &str, _arguments: &[phaircommander_ui::Argument<'_>]) -> Option<String> {
//! #         None
//! #     }
//! # }
//! let app = WorkSurfaceApp::new(
//!     WorkSurface::new(PathBuf::from("/tmp"), PathBuf::from("/var")),
//!     Default::default(),
//!     Box::new(Empty),
//! );
//! assert!(app.about_dialog().is_none());
//! ```

use crate::about::{AboutDialog, AboutFacts};
use crate::app::WorkSurfaceApp;
use crate::draw;
use crate::i18n::Texts;

impl WorkSurfaceApp {
    /// The shell with the facts of the about dialog.
    ///
    /// WHY: the names of the formats live in the crates that open the
    ///       files, and the interface crate may not depend on a sibling
    ///       crate. The composition root hands the facts over — the same
    ///       arrangement as the engine of the rename and the source of the
    ///       preview.
    pub fn with_about_facts(mut self, facts: Box<dyn AboutFacts>) -> Self {
        self.about_facts = Some(facts);
        self
    }

    /// The about dialog, if it is open.
    ///
    /// EXAMPLE:
    /// ```no_run
    /// use phaircommander_ui::app::WorkSurfaceApp;
    /// use phaircommander_ui::surface::WorkSurface;
    /// use std::path::PathBuf;
    ///
    /// # struct Empty;
    /// # impl phaircommander_ui::i18n::Catalogue for Empty {
    /// #     fn lookup_with(&self, _key: &str, _arguments: &[phaircommander_ui::Argument<'_>]) -> Option<String> {
    /// #         None
    /// #     }
    /// # }
    /// let app = WorkSurfaceApp::new(
    ///     WorkSurface::new(PathBuf::from("/tmp"), PathBuf::from("/var")),
    ///     Default::default(),
    ///     Box::new(Empty),
    /// );
    /// assert!(app.about_dialog().is_none());
    /// ```
    pub fn about_dialog(&self) -> Option<&AboutDialog> {
        self.about.as_ref()
    }

    /// Opens the about dialog.
    ///
    /// WHY: the dialog takes the names of the formats when it opens and not
    ///       in every frame. A dialog that asks the crates of the formats in
    ///       every frame pays for the answer in every frame, and the user
    ///       reads a dialog whose content changes while he reads it.
    ///
    /// EXAMPLE:
    /// ```no_run
    /// use phaircommander_ui::app::WorkSurfaceApp;
    /// use phaircommander_ui::surface::WorkSurface;
    /// use std::path::PathBuf;
    ///
    /// # struct Empty;
    /// # impl phaircommander_ui::i18n::Catalogue for Empty {
    /// #     fn lookup_with(&self, _key: &str, _arguments: &[phaircommander_ui::Argument<'_>]) -> Option<String> {
    /// #         None
    /// #     }
    /// # }
    /// let mut app = WorkSurfaceApp::new(
    ///     WorkSurface::new(PathBuf::from("/tmp"), PathBuf::from("/var")),
    ///     Default::default(),
    ///     Box::new(Empty),
    /// );
    /// // WHY: the dialog needs the facts of the application, and the shell
    /// //       has none without them. The dialog therefore stays closed.
    /// app.open_about_dialog();
    /// assert!(app.about_dialog().is_none());
    /// ```
    pub fn open_about_dialog(&mut self) {
        let Some(facts) = self.about_facts.as_ref() else {
            return;
        };
        let dialog = AboutDialog::of(facts.as_ref());
        self.about = Some(dialog);
    }

    /// Draws the about dialog.
    ///
    /// WHY: the dialog is drawn above the surface, with the same colours
    ///       and the same texts as the rest of the program.
    pub(super) fn draw_about_dialog(&mut self, ui: &mut egui::Ui) {
        if self.about.is_none() {
            return;
        }

        let palette = self.palette();
        let profile = self.profile();
        let WorkSurfaceApp {
            about,
            catalogue,
            formats,
            metrics,
            ..
        } = self;
        let texts = Texts::new(catalogue.as_ref());
        let style = draw::DrawStyle::new(
            metrics,
            &palette,
            &texts,
            formats.as_ref(),
            &profile,
            self.context,
        );

        // WHY: the borrow of the dialog ends with the block, so that the
        //       shell can put the dialog away when the user closed the
        //       window with the mouse.
        let closed = {
            let Some(dialog) = about.as_mut() else {
                return;
            };
            crate::about::draw::draw_dialog(ui, dialog, &style);
            !dialog.is_open()
        };
        if closed {
            *about = None;
        }
    }
}
