// SPDX-License-Identifier: AGPL-3.0-or-later
//! The order of the entries survives the closing of a tab.
//!
//! WHAT: the test opens a panel, changes the order of the tab that is
//!       shown, closes the tab, opens it again and reads the order of both
//!       tabs.
//! WHY: FR-18 — the order is remembered per tab. A tab that is closed and
//!       opened again comes back with the order the user gave it, and a
//!       second tab keeps its own order. Without this the user would sort
//!       the list of a tab, close the tab, open it again — and find the
//!       list in the order of the configuration, as if the change had never
//!       happened.
//!
//! EXAMPLE:
//! ```text
//! cargo test -p phaircommander-ui --test sort_order_is_remembered -- --exact
//! ```

#![allow(clippy::unwrap_used, clippy::expect_used)]

use phaircommander_ui::listing::{Sort, SortKey};
use phaircommander_ui::panel::PanelState;
use std::path::PathBuf;

/// The order by the size, descending — the order the user gives the list.
fn by_size_descending() -> Sort {
    Sort::with_direction(
        SortKey::Size,
        phaircommander_ui::listing::SortDirection::Descending,
    )
}

#[test]
fn the_order_of_a_tab_is_remembered() {
    // arrange — a panel with one tab, ordered by the name.
    let mut panel = PanelState::new_with_sort(PathBuf::from("/photos"), Sort::by(SortKey::Name));

    // act — the user changes the order of the tab that is shown.
    panel.set_sort(by_size_descending());

    // assert — the tab carries the order the user gave it.
    assert_eq!(panel.sort(), by_size_descending());
    assert_eq!(panel.default_sort(), Sort::by(SortKey::Name));

    // act — a second tab is opened and ordered in the other direction.
    panel.new_tab();
    panel.set_sort(Sort::by(SortKey::Modified));
    let zweiter = panel.sort();

    // act — the first tab is closed and opened again.
    panel.switch_tab(0);
    assert!(panel.close_tab());
    assert_eq!(panel.closed_tab_count(), 1);
    assert!(panel.reopen_closed_tab());

    // assert — the tab comes back with the order it had.
    assert_eq!(panel.sort(), by_size_descending());
    assert_eq!(panel.tabs().len(), 2);

    // assert — the second tab kept its own order. The tab that was closed
    // and opened again sits at the end of the row, so the other tab is the
    // first one.
    panel.switch_tab(0);
    assert_eq!(panel.sort(), zweiter);
    assert_ne!(panel.sort(), by_size_descending());
}

#[test]
fn a_new_tab_begins_with_the_order_of_the_configuration() {
    // arrange — a panel whose order comes from the configuration.
    let mut panel = PanelState::new_with_sort(PathBuf::from("/photos"), by_size_descending());

    // act — a new tab is opened.
    panel.new_tab();

    // assert — the new tab begins with the order of the panel.
    assert_eq!(panel.sort(), by_size_descending());
    assert_eq!(panel.tabs().len(), 2);
}
