// SPDX-License-Identifier: AGPL-3.0-or-later
//! Every tab of a panel keeps its own state.
//!
//! WHAT: the test opens two tabs of one panel, gives every tab its own
//!       path, its own order and its own view, closes one of them, opens it
//!       again and reads the state of both tabs.
//! WHY: FR-12 — the path, the order, the view, the cursor, the marks and the
//!       filter belong to the tab and not to the panel. Two tabs of one panel
//!       show two different directories in two different orders, and a change
//!       in one tab never touches the other one. A tab that is closed and
//!       opened again comes back with the state it had.
//!
//! EXAMPLE:
//! ```text
//! cargo test -p phaircommander-ui --test each_tab_keeps_its_state -- --exact
//! ```

#![allow(clippy::unwrap_used, clippy::expect_used)]

use phaircommander_ui::listing::{Sort, SortDirection, SortKey};
use phaircommander_ui::panel::{PanelState, ViewMode};
use std::path::PathBuf;

/// The order by the size, descending.
fn by_size_descending() -> Sort {
    Sort::with_direction(SortKey::Size, SortDirection::Descending)
}

/// The order by the name.
fn by_name() -> Sort {
    Sort::by(SortKey::Name)
}

#[test]
fn every_tab_of_a_panel_keeps_its_own_state() {
    // arrange — a panel with one tab.
    let mut panel = PanelState::new(PathBuf::from("/photos"));

    // act — the first tab gets its own path, its own order and its own view.
    panel.set_path(PathBuf::from("/photos/pictures"));
    panel.set_sort(by_size_descending());
    panel.set_view(ViewMode::Compact);

    // act — a second tab is opened and gets another state.
    panel.new_tab();
    panel.set_path(PathBuf::from("/photos/music"));
    panel.set_sort(by_name());
    panel.set_view(ViewMode::Details);

    // assert — two tabs, two paths.
    assert_eq!(panel.tabs().len(), 2);
    assert_eq!(
        panel.tabs()[0].path(),
        std::path::Path::new("/photos/pictures")
    );
    assert_eq!(
        panel.tabs()[1].path(),
        std::path::Path::new("/photos/music")
    );

    // assert — two tabs, two orders, two views.
    assert_eq!(panel.tabs()[0].sort(), by_size_descending());
    assert_eq!(panel.tabs()[1].sort(), by_name());
    assert_eq!(panel.tabs()[0].view(), ViewMode::Compact);
    assert_eq!(panel.tabs()[1].view(), ViewMode::Details);
}

#[test]
fn a_tab_that_is_opened_again_comes_back_with_its_state() {
    // arrange — a panel with two tabs that hold two different states.
    let mut panel = PanelState::new(PathBuf::from("/photos"));
    panel.set_path(PathBuf::from("/photos/pictures"));
    panel.set_sort(by_size_descending());
    panel.set_view(ViewMode::Compact);
    panel.new_tab();
    panel.set_path(PathBuf::from("/photos/music"));
    panel.set_sort(by_name());
    panel.set_view(ViewMode::Details);

    // act — the first tab is closed and opened again.
    panel.switch_tab(0);
    assert!(panel.close_tab());
    assert_eq!(panel.closed_tab_count(), 1);
    assert!(panel.reopen_closed_tab());

    // assert — the tab is back with its path, its order and its view.
    let wieder = &panel.tabs()[panel.tabs().len() - 1];
    assert_eq!(wieder.path(), std::path::Path::new("/photos/pictures"));
    assert_eq!(wieder.sort(), by_size_descending());
    assert_eq!(wieder.view(), ViewMode::Compact);

    // assert — the other tab kept its own state.
    assert_eq!(
        panel.tabs()[0].path(),
        std::path::Path::new("/photos/music")
    );
    assert_eq!(panel.tabs()[0].sort(), by_name());
    assert_eq!(panel.tabs()[0].view(), ViewMode::Details);
}

#[test]
fn a_change_in_one_tab_does_not_change_the_other_tab() {
    // arrange — a panel with two tabs that are ordered in the same way.
    let mut panel = PanelState::new(PathBuf::from("/photos"));
    panel.new_tab();
    assert_eq!(panel.tabs().len(), 2);

    // act — the first tab is ordered in another way.
    panel.switch_tab(0);
    panel.set_sort(by_size_descending());

    // assert — the second tab keeps the order it had.
    assert_eq!(panel.tabs()[0].sort(), by_size_descending());
    assert_eq!(panel.tabs()[1].sort(), by_name());
}
