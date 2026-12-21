// SPDX-License-Identifier: AGPL-3.0-or-later
//! The dispatch of the actions of the shell.
//!
//! WHAT: the part of the shell that carries out an action of the catalogue of
//!       the actions.
//! WHY: every action of the catalogue is named in one place, so that an action
//!       that is added to the catalogue cannot be carried out silently. The arm
//!       that catches the rest reports the action as deferred, and the test of
//!       the workspace proves that every action changes something.
//! SIZE: the dispatch is the longest part of the shell. A file of its own keeps
//!       the shell and the dispatch below the limit of the project, and the
//!       shell keeps the state and the drawing.
//! EXAMPLE:
//! ```text
//! cargo test -p phaircommander-ui
//! ```

use super::{WorkSurfaceApp, parent_of};
use crate::actions::Action;
use crate::commands::Command;

impl WorkSurfaceApp {
    /// Carries out an action.
    ///
    /// WHY: every action of the catalogue is named here, so that an action
    /// that is added to the catalogue cannot be carried out silently. The
    /// catch-all arm reports the action as deferred, and the test of the
    /// workspace proves that every action changes something.
    pub(super) fn dispatch(&mut self, action: Action) {
        self.activity += 1;
        match action.id() {
            "panel.switch" => {
                self.surface.switch_active();
                self.request_verification();
            }
            "panel.swap" => {
                self.surface.swap_panels();
                self.commands.push(Command::SwapPanels);
            }
            "panel.copy" => self.request_transfer(true),
            "panel.move" => self.request_transfer(false),
            "panel.delete" => {
                let side = self.surface.active_side();
                let entries = self.marked_paths();
                self.commands.push(Command::Delete { side, entries });
            }
            "panel.rename" => {
                // WHY: the rename of more than one file runs through the
                //       dialog of the multiple rename. The dialog shows the
                //       new names before the rename runs (FR-34).
                self.open_rename_dialog();
            }
            "panel.mkdir" => {
                let side = self.surface.active_side();
                let path = self.surface.active().path().to_path_buf();
                self.commands.push(Command::CreateDirectory { side, path });
            }
            "panel.right_click" => {
                // WHY: the user writes in the configuration file whether
                //       the right mouse button opens a menu or marks the
                //       file under the pointer. The setting decides, and
                //       the menu of the system belongs to a later
                //       milestone (FR-17, FR-28).
                match self.surface.right_click() {
                    crate::visibility::RightClickAction::ToggleSelection => {
                        self.surface.active_mut().toggle_at_cursor();
                    }
                    crate::visibility::RightClickAction::ContextMenu => {
                        self.defer(action);
                    }
                }
            }
            "panel.undo" => {
                // WHY: the undo takes the last copy back. The surface
                //       knows what can be taken back, and the adapter knows
                //       the file system — the command carries the wish of
                //       the user to the adapter (FR-26).
                self.commands.push(Command::Undo);
            }
            "panel.sync" => {
                // WHY: the synchronisation compares the two panels and
                //       brings the one into the other. The shell knows the
                //       panels; the adapter knows the file system and the
                //       way of the synchronisation (FR-22b).
                let side = self.surface.active_side();
                self.commands.push(Command::Sync { side });
            }
            "panel.view" => {
                let side = self.surface.active_side();
                if let Some(entry) = self.surface.active().cursor_entry() {
                    let path = self.surface.active().path().join(&entry.name);
                    self.commands
                        .push(Command::OpenViewer { side, entry: path });
                }
            }
            "panel.open" => {
                // WHY: the surface knows the name of the entry and not its
                //       kind. A directory is read and an archive opens as a
                //       virtual directory — and the shell decides, because
                //       the shell knows the file system and the formats
                //       (FR-65).
                let side = self.surface.active_side();
                let archive = self.surface.active().archive().cloned();
                if let Some(entry) = self.surface.active().cursor_entry() {
                    let path = self.surface.active().path().join(&entry.name);
                    self.commands.push(Command::OpenEntry {
                        side,
                        path,
                        archive,
                    });
                }
            }
            "panel.open_in_other" => {
                let source = self.surface.active_side();

                // WHY: an entry of an archive is not a file of the disk. The
                //       user takes it out of the archive into the other
                //       panel, and everything else stays in the archive
                //       (FR-66).
                if let Some(view) = self.surface.active().archive().cloned()
                    && let Some(entry) = self.surface.active().cursor_entry()
                {
                    // WHY: the name of the entry is the name that the
                    //       container carries — with the place above it.
                    let full = if view.inside().is_empty() {
                        entry.name.clone()
                    } else {
                        format!("{}/{}", view.inside(), entry.name.trim_end_matches('/'))
                    };
                    self.commands.push(Command::ExtractFromArchive {
                        archive: view.archive().to_path_buf(),
                        entry: full,
                        destination: source.other(),
                    });
                    return;
                }

                let destination = source.other();
                if let Some(entry) = self.surface.active().cursor_entry() {
                    let path = self.surface.active().path().join(&entry.name);
                    self.commands.push(Command::OpenInOtherPanel {
                        source,
                        destination,
                        entry: path,
                    });
                }
            }
            "panel.reload" => {
                let side = self.surface.active_side();
                let path = self.surface.active().path().to_path_buf();
                self.commands.push(Command::LoadDirectory { side, path });
            }
            "panel.parent" => {
                let side = self.surface.active_side();
                let path = parent_of(self.surface.active().path());
                self.commands.push(Command::LoadDirectory { side, path });
            }
            "panel.drives" => self.defer(action),
            "panel.edit" => self.defer(action),
            "panel.filter" => self.surface.active_mut().open_filter(),
            "panel.next_tab" => self.surface.active_mut().next_tab(),
            "panel.prev_tab" => self.surface.active_mut().previous_tab(),
            "panel.tab.new" => self.surface.active_mut().new_tab(),
            "panel.tab.reopen" => {
                self.surface.active_mut().reopen_closed_tab();
            }
            "panel.tab.close" => {
                self.surface.active_mut().close_tab();
            }
            "panel.tab.move_to_other" => {
                self.surface.move_active_tab_to_other();
            }
            "panel.layout.toggle" => {
                self.surface.toggle_arrangement(&self.profile());
            }
            "panel.tree.toggle" => {
                self.surface.active_mut().toggle_tree();
            }
            "panel.quick_view.toggle" => {
                self.surface.quick_view_mut().toggle();
            }
            "panel.job_list.toggle" => {
                self.surface.toggle_job_list();
            }
            "selection.toggle" => self.surface.active_mut().toggle_at_cursor(),
            "selection.all" => self.surface.active_mut().select_all(),
            "selection.none" => self.surface.active_mut().clear_selection(),
            "selection.invert" => self.surface.active_mut().invert_selection(),
            "selection.by_pattern" => self.defer(action),
            "app.menu" => {
                // WHY: the interface draws a menu bar in the top of the
                //       window, and it carries every action of the
                //       catalogue. The action therefore does not open a
                //       menu — it says where the menu is, so that the user
                //       who looks for it with the keyboard finds it.
                self.surface.set_status(crate::surface::StatusMessage {
                    key: "panel-menu-hint".to_string(),
                    arguments: Vec::new(),
                });
            }
            "app.quit" => self.commands.push(Command::Quit),
            "app.about" => {
                // WHY: the about dialog names the formats that the
                //       application really opens (FR-60). The names come
                //       from the enumerations of the crates that open the
                //       files, so that the dialog cannot name a format
                //       that the application cannot open.
                self.open_about_dialog();
            }
            // WHY: the language of the interface is a setting of the
            //       program. The surface names the language, and the shell
            //       writes it into the configuration file (FR-124).
            "app.language.de" => self.choose_language("de"),
            "app.language.en" => self.choose_language("en"),
            "app.language.fr" => self.choose_language("fr"),
            "palette.open" => self.defer(action),
            "viewer.find_next" | "viewer.find_previous" => self.defer(action),
            "viewer.close" => {
                // WHY: the viewer opens in an area of the surface, and the
                //       area takes the room of the panels. The user must be
                //       able to give the room back (FR-50).
                self.surface.close_viewer();
            }
            "rename.conflict_next" | "rename.conflict_previous" => self.defer(action),
            other => {
                // WHY: the tab bindings are the only actions whose
                // identifier carries a number. They are handled here so
                // that the catalogue can grow without a change of this
                // function.
                if let Some(number) = other
                    .strip_prefix("panel.tab.")
                    .and_then(|number| number.parse::<usize>().ok())
                {
                    self.surface
                        .active_mut()
                        .switch_tab(number.saturating_sub(1));
                } else {
                    self.defer(action);
                }
            }
        }
    }
}
