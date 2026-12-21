// SPDX-License-Identifier: AGPL-3.0-or-later
//! The drawing of the about dialog.
//!
//! WHAT: the window of the dialog ([`draw_dialog`]).
//! WHY: the dialog is a window above the two panels, and it is drawn with the
//!       same colours and the same texts as the rest of the surface. Every
//!       text of the dialog comes from the catalogue (FR-05); only the names
//!       of the formats come from the crates that open the files, because
//!       they are names of a thing and not sentences of the interface.
//! BOUNDARY: the drawing reads the state of the dialog and never changes it
//!       — the state is changed by the shell and by the frame of the window.
//!
//! EXAMPLE:
//! ```text
//! cargo test -p phaircommander-ui
//! ```

use crate::about::AboutDialog;
use crate::draw::DrawStyle;
use crate::i18n::{Argument, TextKey};

/// Draws the about dialog.
///
/// WHY: the window is drawn above the surface. The dialog reads its state
///       and never changes it — the state is changed by the shell, and the
///       frame of the window is the only thing that may close the dialog.
pub(crate) fn draw_dialog(ui: &mut egui::Ui, dialog: &mut AboutDialog, style: &DrawStyle<'_>) {
    let title = style.texts.get(TextKey::AboutTitle);
    let mut open = dialog.is_open();
    // WHY: the flag of the button stands beside the flag of the window and
    //       not in it. The window holds its own borrow of its flag, and the
    //       button may not write into a flag that the window holds.
    let mut closed_by_the_button = false;

    let window = egui::Window::new(title)
        .open(&mut open)
        .default_size([420.0, 360.0]);

    // WHY: the answer of the window is not used. The dialog is closed by
    //       the button of the dialog and not by the frame of the window.
    let _ = window.show(ui.ctx(), |ui| {
        ui.label(style.texts.get(TextKey::AboutDescription));
        ui.separator();
        ui.horizontal(|ui| {
            ui.label(style.texts.get(TextKey::AboutVersion));
            ui.label(dialog.version());
        });
        ui.separator();
        // WHY: the number of the formats is the length of the list, and the
        //       list comes from the enumerations of the crates. The number
        //       therefore states the truth about the formats (FR-60).
        ui.label(style.texts.lookup_with(
            TextKey::AboutFormatCount,
            &[Argument::count(dialog.count() as u64)],
        ));
        for entry in dialog.formats() {
            ui.label(entry.as_str());
        }
        ui.separator();
        if ui.button(style.texts.get(TextKey::AboutClose)).clicked() {
            closed_by_the_button = true;
        }
    });

    // WHY: the user can close the window with the mouse. The flag belongs to
    //       the state of the dialog, because the frame draws the window again
    //       and would forget the click.
    if !open || closed_by_the_button {
        dialog.close();
    }
}
