// SPDX-License-Identifier: AGPL-3.0-or-later
//! A tab of a panel.
//!
//! WHAT: the state of a tab — its path, its order, its columns, its view,
//!       its listing, its cursor, its marks and its filter ([`Tab`]).
//! WHY: a tab holds its own state (FR-12): the path, the order, the view,
//!       the cursor, the marks and the filter belong to the tab and not to
//!       the panel. Two tabs of one panel can therefore show two different
//!       directories in two different orders, and the change of one tab
//!       never touches the other. The marks hold *positions* and not paths:
//!       a position keeps its meaning when the order of the list changes,
//!       while a path does not survive a rename that happened somewhere else.
//!       The filter belongs to the tab as well and survives the change of the
//!       directory of that tab (FR-74f).
//! EXAMPLE:
//! ```no_run
//! use phaircommander_ui::panel::Tab;
//! use std::path::PathBuf;
//!
//! let tab = Tab::new(PathBuf::from("/tmp"));
//! assert_eq!(tab.path(), std::path::Path::new("/tmp"));
//! ```

use std::path::{Path, PathBuf};

use crate::filter::{Filter, FilterDepth, FilterField, FilterKind, FilteredIndex};
use crate::listing::{Entry, ListingState, Row, Sort};
use crate::panel::archive_view::ArchiveView;
use crate::panel::columns::{Column, ViewMode};
use crate::panel::selection::Selection;

/// A tab of a panel.
///
/// WHY: the tab is the unit that the user opens, closes and moves between
/// the two panels. Everything the user can change about a place — where it
/// is, how it is ordered, how it looks, where the cursor is and what is
/// marked — belongs to this object and to no other.
#[derive(Debug)]
pub struct Tab {
    path: PathBuf,
    /// The place inside an archive, if the tab shows one.
    ///
    /// WHY: an archive opens as a virtual directory (FR-65), and the tab
    ///       has to remember where in the archive the user is. `None` means
    ///       that the tab shows a directory of the disk.
    archive_view: Option<ArchiveView>,
    sort: Sort,
    columns: Vec<Column>,
    view: ViewMode,
    listing: ListingState,
    cursor: usize,
    selection: Selection,
    scroll_row: usize,
    filter: Filter,
    field: FilterField,
    index: FilteredIndex,
    index_revision: u64,
    index_filter: Filter,
}

impl Tab {
    /// A tab that shows a path.
    ///
    /// EXAMPLE:
    /// ```no_run
    /// use phaircommander_ui::panel::Tab;
    /// use std::path::PathBuf;
    ///
    /// let tab = Tab::new(PathBuf::from("/tmp"));
    /// assert_eq!(tab.path(), std::path::Path::new("/tmp"));
    /// ```
    pub fn new(path: PathBuf) -> Self {
        Self::new_with_sort(path, Sort::by(crate::listing::SortKey::Name))
    }

    /// A tab that shows a path and an order.
    ///
    /// WHY: the order of a tab is read from the configuration when the tab
    ///       is opened (FR-18), and the user may change it afterwards. The
    ///       order therefore belongs to the tab and not to the panel.
    ///
    /// EXAMPLE:
    /// ```no_run
    /// use phaircommander_ui::listing::{Sort, SortKey};
    /// use phaircommander_ui::panel::Tab;
    /// use std::path::PathBuf;
    ///
    /// let tab = Tab::new_with_sort(PathBuf::from("/tmp"), Sort::by(SortKey::Size));
    /// assert_eq!(tab.sort(), Sort::by(SortKey::Size));
    /// ```
    pub fn new_with_sort(path: PathBuf, sort: Sort) -> Self {
        Self {
            listing: ListingState::new(path.clone()),
            path,
            archive_view: None,
            sort,
            columns: Column::all().to_vec(),
            view: ViewMode::default(),
            cursor: 0,
            selection: Selection::new(),
            scroll_row: 0,
            filter: Filter::default(),
            field: FilterField::new(),
            index: FilteredIndex::default(),
            index_revision: 0,
            index_filter: Filter::default(),
        }
    }

    /// The path of the tab.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Changes the path of the tab.
    ///
    /// WHY: the path belongs to the tab and to the listing of the tab, and
    /// the two must not drift apart. The method therefore sets both.
    /// The place inside an archive, if the tab shows one.
    ///
    /// WHY: an archive opens as a virtual directory (FR-65), and the tab
    ///       has to remember where in the archive the user is. `None` means
    ///       that the tab shows a directory of the disk.
    pub fn archive(&self) -> Option<&ArchiveView> {
        self.archive_view.as_ref()
    }

    /// Shows the inside of an archive.
    ///
    /// WHY: the entries of the place are read by the shell and handed
    ///       over. The tab remembers only the place — where in the archive
    ///       the user is — and not the entries themselves (FR-66).
    pub fn set_archive(&mut self, view: ArchiveView) {
        self.archive_view = Some(view);
        self.set_entries(Vec::new());
    }

    /// Shows a directory of the disk again.
    pub fn clear_archive(&mut self) {
        self.archive_view = None;
    }

    /// Changes the path of the tab that is shown.
    ///
    /// WHY: the path belongs to the tab, so that it survives the change of
    ///       the directory of that tab.
    pub fn set_path(&mut self, path: PathBuf) {
        self.listing.set_path(path.clone());
        self.path = path;
    }

    /// The order of the entries.
    pub fn sort(&self) -> Sort {
        self.sort
    }

    /// The columns of the file list.
    pub fn columns(&self) -> &[Column] {
        &self.columns
    }

    /// The way the tab shows its entries.
    pub fn view(&self) -> ViewMode {
        self.view
    }

    /// Changes the way the tab shows its entries.
    ///
    /// WHY: the view belongs to the tab (FR-12), and the user switches it
    ///       for the tab he is looking at.
    pub fn set_view(&mut self, view: ViewMode) {
        self.view = view;
    }

    /// Changes the columns of the file list of the tab.
    ///
    /// WHY: the column set is configurable (FR-17), and the configuration
    ///       hands it over when the tab is opened. The columns belong to the
    ///       tab, so that two tabs of one panel may show different columns.
    pub fn set_columns(&mut self, columns: Vec<Column>) {
        self.columns = columns;
    }

    /// The content of the directory of the tab.
    pub fn listing(&self) -> &ListingState {
        &self.listing
    }

    /// The content of the directory of the tab.
    pub fn listing_mut(&mut self) -> &mut ListingState {
        &mut self.listing
    }

    /// Puts the entries into the listing of the tab.
    ///
    /// WHY: the method refreshes the index of the filter, so that the
    /// entries that pass the filter are known right after they arrived.
    pub fn set_entries(&mut self, entries: Vec<Entry>) {
        self.listing.set_entries(entries);
        self.refresh();
    }

    /// Changes the order of the entries and applies it.
    pub fn set_sort(&mut self, sort: Sort) {
        self.sort = sort;
        self.listing.set_sort(sort);
        self.refresh();
    }

    /// The number of entries that are on the screen.
    ///
    /// WHY: with a filter the screen shows the entries that pass the
    /// filter, so the number of the visible entries is the number of the
    /// matches (FR-74e).
    pub fn row_count(&self) -> usize {
        self.index.len()
    }

    /// The number of entries of the directory, without the filter.
    pub fn total_count(&self) -> usize {
        self.listing.len()
    }

    /// The rows of the screen that are visible.
    ///
    /// WHY: only the visible slice of the list is handed to the widgets, so
    /// that a directory with a hundred thousand entries costs the same in
    /// every frame as a directory with thirty entries (FR-106).
    pub fn visible_rows(&self, first: usize, count: usize) -> Vec<Row<'_>> {
        let listing = &self.listing;
        let mut rows = Vec::new();
        for offset in first..first.saturating_add(count) {
            let Some(position) = self.index.position_of_row(offset) else {
                break;
            };
            let Some(row) = listing.row_at(position, offset) else {
                break;
            };
            rows.push(row);
        }
        rows
    }

    /// The position of the entry the cursor is on.
    pub fn cursor(&self) -> usize {
        self.cursor
    }

    /// The row of the screen in which the entry under the cursor is shown.
    pub fn cursor_row(&self) -> Option<usize> {
        self.index.row_of_position(self.cursor)
    }

    /// The entry the cursor is on.
    ///
    /// WHY: an entry that the filter hides is not on the screen, and the
    /// cursor does not point at it. The answer is therefore `None` when the
    /// entry under the cursor does not pass the filter.
    pub fn cursor_entry(&self) -> Option<&Entry> {
        if !self.index.contains(self.cursor) {
            return None;
        }
        self.listing.entry_at(self.cursor)
    }

    /// Moves the cursor to the given position.
    ///
    /// WHY: a position that is not on the screen is refused, because the
    /// cursor has to point at an entry the user can see. The cursor then
    /// goes to the last entry that is on the screen.
    pub fn set_cursor(&mut self, position: usize) {
        if self.index.contains(position) {
            self.cursor = position;
            return;
        }
        if let Some(last) = self.index.positions().last() {
            self.cursor = *last;
        } else {
            self.cursor = 0;
        }
    }

    /// Moves the cursor to the entry in the given row of the screen.
    ///
    /// WHY: the row is the unit the user sees. The home key goes to the
    /// first row and the end key to the last one, and both are rows of the
    /// list that the filter makes visible.
    pub fn set_cursor_row(&mut self, row: usize) {
        let last = self.row_count().saturating_sub(1);
        if let Some(position) = self.index.position_of_row(row.min(last)) {
            self.cursor = position;
        }
    }

    /// Moves the cursor by a number of rows.
    pub fn move_cursor(&mut self, rows: isize) {
        let current = self.cursor_row().unwrap_or(0);
        let last = self.row_count().saturating_sub(1) as isize;
        let target = (current as isize + rows).clamp(0, last);
        if let Some(position) = self.index.position_of_row(target as usize) {
            self.cursor = position;
        }
    }

    /// Puts the cursor back onto an entry that is on the screen.
    ///
    /// WHY: when the filter changes, the entry under the cursor can stop
    /// passing the filter. The cursor then goes to the first entry that
    /// passes it, and it never points at an entry that is not on the screen.
    pub fn reconcile_cursor(&mut self) {
        if self.index.is_empty() {
            self.cursor = 0;
            self.scroll_row = 0;
            return;
        }
        if !self.index.contains(self.cursor)
            && let Some(first) = self.index.positions().first()
        {
            self.cursor = *first;
        }
        self.set_scroll_row(self.scroll_row);
    }

    /// Rebuilds the index of the entries that pass the filter.
    ///
    /// WHY: the index is built when the filter or the directory changes and
    /// not in every frame. The method compares the filter and the revision
    /// of the listing and does nothing when both are the same.
    pub fn refresh(&mut self) {
        let revision = self.listing.revision();
        if revision != self.index_revision || self.filter != self.index_filter {
            let index =
                FilteredIndex::build(self.listing.entries(), self.listing.order(), &self.filter);
            self.index = index;
            self.index_revision = revision;
            self.index_filter = self.filter.clone();
        }
        self.reconcile_cursor();
    }

    /// The marked entries of the tab.
    pub fn selection(&self) -> &Selection {
        &self.selection
    }

    /// Whether the entry with the position is marked.
    pub fn is_marked(&self, position: usize) -> bool {
        self.selection.contains(position)
    }

    /// Switches the mark of the entry with the position.
    pub fn toggle_at(&mut self, position: usize) {
        self.selection.toggle(position);
    }

    /// Switches the mark of the entry the cursor is on.
    pub fn toggle_at_cursor(&mut self) {
        if self.row_count() > 0 {
            self.selection.toggle(self.cursor);
        }
    }

    /// Marks every entry that is on the screen.
    ///
    /// WHY: with a filter the user marks what he sees, and not the entries
    /// that the filter hides.
    pub fn select_all(&mut self) {
        self.selection = Selection::new();
        let positions: Vec<usize> = self.index.positions().to_vec();
        for position in positions {
            self.selection.insert(position);
        }
    }

    /// Removes every mark.
    pub fn clear_selection(&mut self) {
        self.selection.clear();
    }

    /// Inverts the marks of every entry that is on the screen.
    pub fn invert_selection(&mut self) {
        let positions: Vec<usize> = self.index.positions().to_vec();
        for position in positions {
            self.selection.toggle(position);
        }
    }

    /// The marked entries, in the order of the listing.
    pub fn marked_entries(&self) -> Vec<&Entry> {
        let listing = &self.listing;
        self.selection
            .positions()
            .filter_map(|position| listing.entry_at(position))
            .collect()
    }

    /// The first row of the screen.
    pub fn scroll_row(&self) -> usize {
        self.scroll_row
    }

    /// Scrolls to the given row.
    pub fn set_scroll_row(&mut self, row: usize) {
        self.scroll_row = row.min(self.row_count().saturating_sub(1));
    }

    /// Scrolls by a number of rows.
    pub fn scroll_by(&mut self, rows: isize) {
        let target = (self.scroll_row as isize + rows).max(0) as usize;
        self.set_scroll_row(target);
    }

    /// Scrolls so that the cursor is inside the window of `rows` rows.
    ///
    /// WHY: the cursor and the scroll position are two states, and the
    /// cursor must never leave the screen — a file manager that scrolls away
    /// from its own cursor has lost the place the user was at.
    pub fn ensure_cursor_visible(&mut self, rows: usize) {
        if rows == 0 {
            return;
        }
        let Some(view_row) = self.cursor_row() else {
            return;
        };
        let first = self.scroll_row;
        if view_row < first {
            self.scroll_row = view_row;
        } else if view_row >= first + rows {
            self.scroll_row = view_row + 1 - rows;
        }
        self.set_scroll_row(self.scroll_row);
    }

    /// The filter of the tab.
    pub fn filter(&self) -> &Filter {
        &self.filter
    }

    /// The text in the filter field.
    pub fn filter_text(&self) -> &str {
        self.field.text()
    }

    /// Whether the line with the filter field is drawn.
    ///
    /// WHY: the line is drawn while the field is being edited and while the
    /// filter is in use. A filter that was cancelled leaves no line behind.
    pub fn is_filter_visible(&self) -> bool {
        self.field.is_visible() || self.filter.is_active()
    }

    /// Whether the filter field has the focus.
    pub fn is_filter_editing(&self) -> bool {
        self.field.is_editing()
    }

    /// The number of entries that pass the filter.
    pub fn matching_count(&self) -> usize {
        self.index.len()
    }

    /// Shows the filter field and puts the caret into it.
    pub fn open_filter(&mut self) {
        self.field.open();
    }

    /// Writes the text into the filter field and applies it.
    pub fn set_filter_text(&mut self, text: &str) {
        self.field.set_text(text);
        self.apply_filter();
    }

    /// Inserts text into the filter field and applies it.
    pub fn filter_insert(&mut self, text: &str) {
        self.field.insert(text);
        self.apply_filter();
    }

    /// Deletes the character before the caret and applies the filter.
    pub fn filter_backspace(&mut self) {
        self.field.backspace();
        self.apply_filter();
    }

    /// Deletes the character at the caret and applies the filter.
    pub fn filter_delete(&mut self) {
        self.field.delete();
        self.apply_filter();
    }

    /// Moves the caret in the filter field.
    pub fn filter_move_caret(&mut self, delta: isize) {
        self.field.move_caret(delta);
    }

    /// The position of the caret in the filter field.
    pub fn filter_caret(&self) -> usize {
        self.field.caret()
    }

    /// Puts the caret in front of the text of the filter field.
    pub fn filter_caret_to_start(&mut self) {
        self.field.caret_to_start();
    }

    /// Puts the caret behind the text of the filter field.
    pub fn filter_caret_to_end(&mut self) {
        self.field.caret_to_end();
    }

    /// Confirms the filter: the text stays and the field loses the focus.
    pub fn confirm_filter(&mut self) {
        self.field.confirm();
    }

    /// Cancels the filter: the text is cleared and the line is hidden.
    pub fn cancel_filter(&mut self) {
        self.field.clear();
        self.filter = self.filter.without_pattern();
        self.refresh();
    }

    /// Limits the filter to the files, to the directories or to both.
    pub fn set_filter_kind(&mut self, kind: FilterKind) {
        self.filter = Filter::new(self.filter.pattern().clone(), kind, self.filter.depth());
        self.refresh();
    }

    /// Changes the depth the filter reaches.
    pub fn set_filter_depth(&mut self, depth: FilterDepth) {
        self.filter = Filter::new(self.filter.pattern().clone(), self.filter.kind(), depth);
        self.refresh();
    }

    /// Reads the text of the field into the filter.
    ///
    /// WHY: the text of the field is the pattern, and the pattern is
    /// applied while the user types — there is no delay between the key
    /// stroke and the new list (FR-74a).
    fn apply_filter(&mut self) {
        let kind = self.filter.kind();
        let depth = self.filter.depth();
        self.filter = Filter::from_text(self.field.text(), kind, depth);
        self.refresh();
    }
}

#[cfg(test)]
// WHY: a test may fail loudly when its arrangement is wrong. The rule
// that forbids a panic applies to the production code, and it is enforced
// there.
mod tests {
    use super::*;
    use crate::listing::{Entry, EntryKind};

    /// A tab with three entries.
    fn tab() -> Tab {
        let mut tab = Tab::new(PathBuf::from("/photos"));
        tab.set_entries(vec![
            Entry::new("a.txt", EntryKind::File),
            Entry::new("b.txt", EntryKind::File),
            Entry::new("c.txt", EntryKind::File),
        ]);
        tab
    }

    #[test]
    fn a_new_tab_shows_the_columns_and_the_detailed_list() {
        // arrange
        let tab = Tab::new(PathBuf::from("/photos"));

        // act, assert
        // WHY: the order of a tab is the order of the specification: the
        //       name comes first, and the rest follows (FR-18).
        assert_eq!(tab.columns(), Column::all().as_slice());
        assert_eq!(tab.view(), ViewMode::Details);
    }

    #[test]
    fn every_tab_has_its_own_path_and_its_own_cursor() {
        // arrange
        let mut erstes = tab();
        let mut zweites = tab();

        // act
        erstes.set_path(PathBuf::from("/photos/2024"));
        erstes.set_cursor(2);
        zweites.set_cursor(0);

        // assert
        // WHY: two tabs of one panel are two directories, and the cursor of
        //       one is not the cursor of the other.
        assert_eq!(erstes.path(), Path::new("/photos/2024"));
        assert_eq!(zweites.path(), Path::new("/photos"));
        assert_eq!(erstes.cursor(), 2);
        assert_eq!(zweites.cursor(), 0);
    }

    #[test]
    fn the_sort_of_a_tab_is_the_one_of_its_own() {
        // arrange
        let mut erstes = tab();
        let zweites = tab();

        // act
        erstes.set_sort(Sort::by(crate::listing::SortKey::Size));

        // assert
        // WHY: the sort belongs to the tab, and not to the panel. Two tabs
        //       of one panel can show the same directory in two orders.
        assert_eq!(erstes.sort(), Sort::by(crate::listing::SortKey::Size));
        assert_eq!(zweites.sort(), Sort::by(crate::listing::SortKey::Name));
    }

    #[test]
    fn the_selection_of_a_tab_is_its_own() {
        // arrange
        let mut erstes = tab();
        let zweites = tab();

        // act
        erstes.toggle_at(0);
        erstes.toggle_at(2);

        // assert
        // WHY: the marks of a tab are the marks of that tab. A tab that
        //       takes the marks of another one would delete the wrong
        //       files.
        assert!(erstes.is_marked(0));
        assert!(erstes.is_marked(2));
        assert!(!zweites.is_marked(0));
        assert_eq!(erstes.marked_entries().len(), 2);
    }

    #[test]
    fn the_filter_of_a_tab_is_its_own() {
        // arrange
        let mut erstes = tab();
        let zweites = tab();

        // act
        erstes.set_filter_text("a");

        // assert
        // WHY: the filter belongs to the tab, and not to the panel.
        assert_eq!(erstes.filter_text(), "a");
        assert_eq!(zweites.filter_text(), "");
        assert_eq!(erstes.matching_count(), 1);
    }
}
