// SPDX-License-Identifier: AGPL-3.0-or-later
//! The user interface of PhairCommander.
//!
//! WHAT: the crate that draws the two panels, the theme and the dialogs.
//! WHY: egui draws its widgets itself, so the application can use one code
//!       path on all six platforms. The state of a directory list is kept
//!       outside of the immediate mode context, so that a list with a
//!       hundred thousand entries is not rebuilt in every frame.
//! BOUNDARY: this crate draws and it holds the state of the interface. It
//!       performs no file operation itself, it opens no network connection
//!       and it does not know how the platform spells a menu. Every operation
//!       leaves the surface as a [`Command`] with its source and its
//!       destination named.
//!
//! MILESTONE: the crate is created in M0, the theme in M0 as well. The two
//! panels, the keyboard operation and the action palette arrive in M1 and
//! M2.
//!
//! EXAMPLE:
//! ```no_run
//! use phaircommander_ui::{visuals, Theme};
//!
//! let visuals = visuals(Theme::Dark, false);
//! assert!(visuals.dark_mode);
//! ```

pub mod about;
pub mod actions;
pub mod app;
pub mod commands;
pub mod context;
pub mod draw;
pub mod filter;
pub mod format;
pub mod i18n;
pub mod input;
pub mod jobs;
pub mod keymap_view;
pub mod layout;
pub mod listing;
pub mod metrics;
pub mod panel;
pub mod preview;
pub mod refresh;
pub mod rename;
pub mod surface;
pub mod theme;
pub mod undo;
pub mod visibility;

pub use about::{AboutDialog, AboutFacts};
pub use actions::{Action, ActionCategory, MenuGroup};
pub use app::WorkSurfaceApp;
pub use commands::{Command, Request};
pub use context::Context;
pub use filter::{Filter, FilterDepth, FilterField, FilterKind, FilterPattern};
pub use format::{Formats, PlainFormats};
pub use i18n::{Argument, ArgumentValue, Catalogue, TextKey, Texts};
pub use input::PrimaryModifier;
pub use jobs::{JobKind, JobSource, JobState, JobSummary};
pub use keymap_view::{Binding, BindingError, InputEvent, Key, KeyStroke, KeymapView, Modifiers};
pub use layout::{LayoutProfile, PanelArrangement, PanelStructure, VisibleAreas, arrangement_of};
pub use listing::{Entry, EntryKind, ListingState, Sort, SortDirection, SortKey};
pub use metrics::{Metrics, Platform};
pub use panel::{
    Column, DirectoryTree, PanelFocus, PanelSide, PanelState, Selection, Tab, ViewMode,
};
pub use preview::{Preview, PreviewSource, QuickView};
pub use refresh::RefreshPolicy;
pub use rename::{
    Conflict, ConflictKind, NamedTemplate, PreviewProblem, PreviewRow, ProblemKind, RenameDialog,
    RenameEngine, RenameFile, RenameFocus, RenamePair, RenamePreview, RenameRequest, RenameRule,
    ReplaceRule, TemplateStore, TemplateStoreError,
};
pub use surface::{MarkedEntry, PanelError, PanelPair, TransferRequest, WorkSurface};
pub use theme::{Palette, Theme, contrast_ratio, visuals};
pub use undo::{UndoAvailability, UndoScope};
