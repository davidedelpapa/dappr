//! Joining two tables on the values of key columns:
//! [`join`](DTable::join), [`left_join`](DTable::left_join) and
//! [`outer_join`](DTable::outer_join).
//!
//! ```
//! use dappr::prelude::*;
//!
//! let mut crates = DTable::with_columns(&["crate", "downloads"]);
//! crates.push_row(("serde", 300));
//! crates.push_row(("tokio", 200));
//! let mut owners = DTable::with_columns(&["crate", "owner"]);
//! owners.push_row(("serde", "dtolnay"));
//!
//! let both = crates.join(&owners, "crate");
//! assert_eq!(both.headers(), ["crate", "downloads", "owner"]);
//! assert_eq!(both.n_rows(), 1);
//!
//! let all = crates.left_join(&owners, "crate");
//! assert_eq!(all.n_rows(), 2);
//! assert_eq!(all.get(1, "owner"), Some(&Cell::Null));
//! ```
use super::group::unique_name;
use super::table::{Cell, DColumn, DTable, KeyCell};
use std::collections::HashMap;

/// The key columns of a join: one name both tables share (`"crate"`), a
/// pair when the names differ (`("crate", "name")`: this table's, then the
/// other's), or several of either (`&["region", "month"]`).
pub trait JoinOn {
    /// The pairs of key columns: this table's name, the other table's.
    fn join_on(self) -> Vec<(String, String)>;
}

impl JoinOn for &str {
    fn join_on(self) -> Vec<(String, String)> {
        vec![(self.to_string(), self.to_string())]
    }
}

impl JoinOn for (&str, &str) {
    fn join_on(self) -> Vec<(String, String)> {
        vec![(self.0.to_string(), self.1.to_string())]
    }
}

impl JoinOn for &[&str] {
    fn join_on(self) -> Vec<(String, String)> {
        self.iter().flat_map(|name| name.join_on()).collect()
    }
}

impl<const N: usize> JoinOn for &[&str; N] {
    fn join_on(self) -> Vec<(String, String)> {
        self.as_slice().join_on()
    }
}

impl JoinOn for &[(&str, &str)] {
    fn join_on(self) -> Vec<(String, String)> {
        self.iter().flat_map(|pair| pair.join_on()).collect()
    }
}

impl<const N: usize> JoinOn for &[(&str, &str); N] {
    fn join_on(self) -> Vec<(String, String)> {
        self.as_slice().join_on()
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Inner,
    Left,
    Outer,
}

impl DTable {
    /// A new table with the rows of this table and `other` whose keys
    /// match, side by side: this table's columns, then the other's (its key
    /// columns aside). A row that matches several rows appears once for
    /// each. Rows without a match are left out.
    ///
    /// Missing keys never match. A column of `other` whose name this table
    /// already uses is renamed with `_right`. The keys are compared as
    /// values: the number `7` doesn't match the text `"7"`.
    pub fn join(&self, other: &DTable, on: impl JoinOn) -> DTable {
        self.join_kind(other, on, Kind::Inner)
    }

    /// Like [`join`](DTable::join), but every row of this table is kept:
    /// those without a match get missing values in the other's columns.
    /// The usual way to add details from a second table.
    pub fn left_join(&self, other: &DTable, on: impl JoinOn) -> DTable {
        self.join_kind(other, on, Kind::Left)
    }

    /// Like [`join`](DTable::join), but every row of both tables is kept:
    /// the other's rows without a match come last, with their keys in this
    /// table's key columns.
    ///
    /// ```
    /// # use dappr::prelude::*;
    /// let mut march = DTable::with_columns(&["crate", "march"]);
    /// march.push_row(("serde", 10));
    /// let mut april = DTable::with_columns(&["name", "april"]);
    /// april.push_row(("tokio", 7));
    /// let both = march.outer_join(&april, ("crate", "name"));
    /// assert_eq!(both.headers(), ["crate", "march", "april"]);
    /// assert_eq!(both.get(1, "crate"), Some(&Cell::from("tokio")));
    /// assert_eq!(both.get(1, "march"), Some(&Cell::Null));
    /// ```
    pub fn outer_join(&self, other: &DTable, on: impl JoinOn) -> DTable {
        self.join_kind(other, on, Kind::Outer)
    }

    fn join_kind(&self, other: &DTable, on: impl JoinOn, kind: Kind) -> DTable {
        let on = on.join_on();
        let left_keys: Vec<Option<&DColumn>> =
            on.iter().map(|(left, _)| self.column(left)).collect();
        let right_keys: Vec<Option<&DColumn>> =
            on.iter().map(|(_, right)| other.column(right)).collect();
        // A row's key, or `None` when it can't match: a key is missing, or
        // a key column is unknown.
        let key = |columns: &[Option<&DColumn>], row: usize| -> Option<Vec<KeyCell>> {
            if columns.is_empty() {
                return None;
            }
            columns
                .iter()
                .map(|column| {
                    let cell = &(*column)?.cells[row];
                    (!cell.is_null()).then(|| KeyCell::from(cell))
                })
                .collect()
        };

        let mut index: HashMap<Vec<KeyCell>, Vec<usize>> = HashMap::new();
        for row in 0..other.n_rows() {
            if let Some(key) = key(&right_keys, row) {
                index.entry(key).or_default().push(row);
            }
        }
        let mut pairs: Vec<(Option<usize>, Option<usize>)> = Vec::new();
        let mut matched = vec![false; other.n_rows()];
        for row in 0..self.n_rows() {
            match key(&left_keys, row).and_then(|key| index.get(&key)) {
                Some(rows) => {
                    for &theirs in rows {
                        matched[theirs] = true;
                        pairs.push((Some(row), Some(theirs)));
                    }
                }
                None if kind != Kind::Inner => pairs.push((Some(row), None)),
                None => {}
            }
        }
        if kind == Kind::Outer {
            pairs.extend(
                (0..other.n_rows())
                    .filter(|&row| !matched[row])
                    .map(|row| (None, Some(row))),
            );
        }

        let cell = |column: &DColumn, row: Option<usize>| {
            row.map_or(Cell::Null, |row| column.cells[row].clone())
        };
        let mut columns: Vec<DColumn> = self
            .columns
            .iter()
            .map(|column| {
                // In the other's rows of an outer join, the keys come from
                // the other's key columns.
                let from_right = on
                    .iter()
                    .zip(&right_keys)
                    .find(|((left, _), _)| *left == column.title)
                    .and_then(|(_, right)| *right);
                DColumn {
                    title: column.title.clone(),
                    cells: pairs
                        .iter()
                        .map(|&(left, right)| match (left, from_right) {
                            (None, Some(keys)) => cell(keys, right),
                            _ => cell(column, left),
                        })
                        .collect(),
                }
            })
            .collect();
        let right_key_names: Vec<&String> = on.iter().map(|(_, right)| right).collect();
        for column in other
            .columns
            .iter()
            .filter(|column| !right_key_names.contains(&&column.title))
        {
            let taken: Vec<String> = columns.iter().map(|column| column.title.clone()).collect();
            let title = if taken.contains(&column.title) {
                unique_name(&format!("{}_right", column.title), &taken)
            } else {
                column.title.clone()
            };
            columns.push(DColumn {
                title,
                cells: pairs
                    .iter()
                    .map(|&(_, right)| cell(column, right))
                    .collect(),
            });
        }
        DTable {
            title: self.title.clone(),
            columns,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn crates() -> DTable {
        let mut table = DTable::with_columns(&["crate", "year", "downloads"]);
        table.push_row(("serde", 2025, 300));
        table.push_row(("tokio", 2025, 200));
        table.push_row(("serde", 2026, 320));
        table.push_row((None::<&str>, 2026, 1));
        table
    }

    fn owners() -> DTable {
        let mut table = DTable::with_columns(&["name", "owner", "downloads"]);
        table.push_row(("serde", "dtolnay", 1));
        table.push_row(("serde", "oli-obk", 2));
        table.push_row(("rand", "rust-random", 3));
        table.push_row((None::<&str>, "nobody", 4));
        table
    }

    fn column(table: &DTable, name: &str) -> Vec<Cell> {
        table
            .column(name)
            .map(|column| column.cells().to_vec())
            .unwrap_or_default()
    }

    #[test]
    fn inner_join_keeps_the_matches_many_to_many() {
        let both = crates().join(&owners(), ("crate", "name"));
        assert_eq!(
            both.headers(),
            ["crate", "year", "downloads", "owner", "downloads_right"]
        );
        assert_eq!(both.n_rows(), 4);
        assert_eq!(
            column(&both, "owner"),
            [
                Cell::from("dtolnay"),
                Cell::from("oli-obk"),
                Cell::from("dtolnay"),
                Cell::from("oli-obk")
            ]
        );
        assert_eq!(column(&both, "year")[2], Cell::from(2026));
    }

    #[test]
    fn left_join_keeps_every_row_of_this_table() {
        let all = crates().left_join(&owners(), ("crate", "name"));
        assert_eq!(all.n_rows(), 6);
        assert_eq!(column(&all, "crate")[2], Cell::from("tokio"));
        assert_eq!(column(&all, "owner")[2], Cell::Null);
        // A missing key matches nothing, not even another missing key.
        assert_eq!(column(&all, "owner")[5], Cell::Null);
    }

    #[test]
    fn outer_join_adds_the_others_unmatched_rows() {
        let all = crates().outer_join(&owners(), ("crate", "name"));
        assert_eq!(all.n_rows(), 8);
        assert_eq!(column(&all, "crate")[6], Cell::from("rand"));
        assert_eq!(column(&all, "owner")[6], Cell::from("rust-random"));
        assert_eq!(column(&all, "year")[6], Cell::Null);
        assert_eq!(column(&all, "crate")[7], Cell::Null);
        assert_eq!(column(&all, "owner")[7], Cell::from("nobody"));
    }

    #[test]
    fn several_keys_must_all_match() {
        let mut targets = DTable::with_columns(&["crate", "year", "target"]);
        targets.push_row(("serde", 2026, 350));
        targets.push_row(("serde", 2027, 400));
        let both = crates().join(&targets, &["crate", "year"]);
        assert_eq!(both.n_rows(), 1);
        assert_eq!(both.get(0, "downloads"), Some(&Cell::from(320)));
        assert_eq!(both.headers(), ["crate", "year", "downloads", "target"]);
        let pairs = crates().join(&targets, &[("crate", "crate"), ("year", "year")]);
        assert_eq!(pairs, both);
    }

    #[test]
    fn keys_compare_as_values() {
        let mut numbers = DTable::with_columns(&["id"]);
        numbers.push_row([7]);
        numbers.push_row([0]);
        let mut texts = DTable::with_columns(&["id", "label"]);
        texts.push_row(("7", "seven"));
        texts.push_row((-0.0, "zero"));
        let both = numbers.join(&texts, "id");
        assert_eq!(column(&both, "label"), [Cell::from("zero")]);
    }

    #[test]
    fn unknown_keys_match_nothing() {
        assert_eq!(crates().join(&owners(), "nope").n_rows(), 0);
        assert_eq!(crates().left_join(&owners(), "crate").n_rows(), 4);
        assert_eq!(crates().outer_join(&owners(), "crate").n_rows(), 8);
        let none: &[&str] = &[];
        assert_eq!(crates().join(&owners(), none).n_rows(), 0);
    }

    #[test]
    fn clashing_names_get_a_number_after_right() {
        let mut left = DTable::with_columns(&["k", "v", "v_right"]);
        left.push_row(("a", 1, 2));
        let mut right = DTable::with_columns(&["k", "v"]);
        right.push_row(("a", 3));
        assert_eq!(
            left.join(&right, "k").headers(),
            ["k", "v", "v_right", "v_right2"]
        );
    }
}
