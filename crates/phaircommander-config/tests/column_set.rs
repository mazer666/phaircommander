// SPDX-License-Identifier: AGPL-3.0-or-later
//! Integration test: the column set of the panels comes from the file.
//!
//! WHAT: the test reads configuration documents that name a column set and
//!       compares the result with the list that was written down.
//! WHY: FR-17 — the column set is a decision of the user. The file names the
//!       columns in a fixed spelling, and the reader has to deliver exactly
//!       that list in exactly that order: a column that the user removed has
//!       to be gone, and a column that the user put at the front has to be
//!       at the front. A reader that reorders the list or that invents a
//!       column turns the setting into a decoration.
//!
//! EXAMPLE:
//! ```text
//! cargo test -p phaircommander-config --test column_set -- --exact
//! ```

#![allow(clippy::unwrap_used, clippy::expect_used)]

use phaircommander_config::{ColumnName, Config, parse_toml};

/// The configuration file that ships with the repository.
const SHIPPED_DEFAULTS: &str = include_str!("../../../config/defaults.toml");

/// Reads a document and fails loudly when it is refused.
fn read(source: &str) -> Config {
    match parse_toml(source) {
        Ok(config) => config,
        Err(error) => panic!("the document should be valid: {error}"),
    }
}

#[test]
fn the_column_set_is_exactly_the_configured_list() {
    // arrange
    let source = "schema_version = 1\n[panels]\ncolumns = [\"size\", \"name\"]\n";

    // act
    let config = read(source);

    // assert — the list is exactly the one of the file, in its order.
    assert_eq!(
        config.panels.columns,
        vec![ColumnName::Size, ColumnName::Name],
        "{:?}",
        config.panels.columns
    );
}

#[test]
fn a_column_that_is_removed_from_the_file_is_gone() {
    // arrange — the file of the specification without the column "type".
    let source = "schema_version = 1\n[panels]\ncolumns = [\"name\", \"size\", \"date\"]\n";

    // act
    let config = read(source);

    // assert
    assert_eq!(config.panels.columns.len(), 3);
    assert!(
        !config.panels.columns.contains(&ColumnName::Type),
        "{:?}",
        config.panels.columns
    );
}

#[test]
fn a_file_without_a_column_set_shows_the_four_columns() {
    // arrange — a file that names no column at all.
    let source = "schema_version = 1\n";

    // act
    let config = read(source);

    // assert — the four columns of the specification, in their order.
    assert_eq!(config.panels.columns, ColumnName::all().to_vec());
    assert_eq!(
        config.panels.columns,
        vec![
            ColumnName::Name,
            ColumnName::Size,
            ColumnName::Date,
            ColumnName::Type
        ]
    );
}

#[test]
fn the_shipped_file_names_the_four_columns() {
    // arrange
    let config = read(SHIPPED_DEFAULTS);

    // act
    let columns = config.panels.columns.clone();

    // assert
    assert_eq!(columns, ColumnName::all().to_vec());
}

#[test]
fn a_column_that_does_not_exist_is_refused() {
    // arrange — the misspelled column of a user.
    let source = "schema_version = 1\n[panels]\ncolumns = [\"name\", \"colour\"]\n";

    // act
    let result = parse_toml(source);

    // assert — the file is refused and the name of the column is in the
    // message, otherwise the user cannot find the typo.
    let error = match result {
        Ok(_) => panic!("the unknown column was accepted"),
        Err(error) => error,
    };
    let message = error.to_string();
    assert!(message.contains("colour"), "{message}");
}

#[test]
fn the_order_and_the_direction_come_from_the_file() {
    // arrange
    let source = "schema_version = 1\n[panels]\nsort = \"size\"\nsort_direction = \"descending\"\n";

    // act
    let config = read(source);

    // assert
    assert_eq!(config.panels.sort.as_str(), "size");
    assert_eq!(config.panels.sort_direction.as_str(), "descending");
}

#[test]
fn a_sort_that_does_not_exist_is_refused() {
    // arrange — the misspelled order of a user.
    let source = "schema_version = 1\n[panels]\nsort = \"date\"\n";

    // act
    let result = parse_toml(source);

    // assert
    let error = match result {
        Ok(_) => panic!("the unknown order was accepted"),
        Err(error) => error,
    };
    let message = error.to_string();
    assert!(message.contains("date"), "{message}");
}
