//! Everyday reshaping of a [`DTable`]: new and renamed columns, missing
//! values, slices, stacking tables, [`describe`](DTable::describe), and
//! turning long tables wide and back ([`pivot`](DTable::pivot),
//! [`unpivot`](DTable::unpivot)).
//!
//! Each method gives a new table and leaves the old one as it was.
use super::group::{Agg, unique_name};
use super::table::{Cell, DColumn, DTable, IntoColumns, KeyCell, Row};
use std::collections::{HashMap, HashSet};

impl DTable {
    /// A new table with a column worked out from each row: replaced if the
    /// table has a column of that name, added at the end if not.
    ///
    /// ```
    /// # use dappr::prelude::*;
    /// let mut orders = DTable::with_columns(&["units", "price"]);
    /// orders.push_row((2, 10.0));
    /// orders.push_row((3, None::<f64>));
    /// let orders = orders.with_column("total", |row| {
    ///     Some(row.number("units")? * row.number("price")?)
    /// });
    /// assert_eq!(orders.row(0).unwrap().number("total"), Some(20.0));
    /// assert_eq!(orders.get(1, "total"), Some(&Cell::Null));
    /// ```
    pub fn with_column<T: Into<Cell>>(&self, name: &str, value: impl Fn(&Row) -> T) -> DTable {
        let cells: Vec<Cell> = self.rows().map(|row| value(&row).into()).collect();
        let mut out = self.clone();
        match out.columns.iter_mut().find(|column| column.name == name) {
            Some(column) => column.cells = cells,
            None => out.columns.push(DColumn {
                name: name.to_string(),
                cells,
            }),
        }
        out
    }

    /// A new table with the column `from` named `to`, in the same place. A
    /// column already named `to` is dropped; an unknown `from` changes
    /// nothing.
    pub fn rename(&self, from: &str, to: &str) -> DTable {
        if self.column(from).is_none() || from == to {
            return self.clone();
        }
        let mut out = self.clone();
        out.columns.retain(|column| column.name != to);
        if let Some(column) = out.columns.iter_mut().find(|column| column.name == from) {
            column.name = to.to_string();
        }
        out
    }

    /// A new table without these columns; the opposite of
    /// [`select`](DTable::select). Unknown names are skipped.
    pub fn drop(&self, columns: impl IntoColumns) -> DTable {
        let gone = columns.into_columns();
        DTable {
            title: self.title.clone(),
            columns: self
                .columns
                .iter()
                .filter(|column| !gone.contains(&column.name))
                .cloned()
                .collect(),
        }
    }

    /// A new table with each different row once, where it first appears.
    /// For one row per value of some columns, use
    /// `group_by(columns).head(1)`.
    pub fn distinct(&self) -> DTable {
        let mut seen = HashSet::new();
        let rows: Vec<usize> = (0..self.n_rows())
            .filter(|&row| {
                let key: Vec<KeyCell> = self
                    .columns
                    .iter()
                    .map(|column| KeyCell::from(&column.cells[row]))
                    .collect();
                seen.insert(key)
            })
            .collect();
        self.with_rows(&rows)
    }

    /// A new table without the rows that miss a value in any of `columns`.
    /// For any column at all: `table.drop_missing(table.headers())`.
    ///
    /// ```
    /// # use dappr::prelude::*;
    /// let mut readings = DTable::with_columns(&["day", "level"]);
    /// readings.push_row(("Mon", Some(3.0)));
    /// readings.push_row(("Tue", None::<f64>));
    /// assert_eq!(readings.drop_missing("level").n_rows(), 1);
    /// ```
    pub fn drop_missing(&self, columns: impl IntoColumns) -> DTable {
        let columns: Vec<&DColumn> = columns
            .into_columns()
            .iter()
            .filter_map(|name| self.column(name))
            .collect();
        let rows: Vec<usize> = (0..self.n_rows())
            .filter(|&row| columns.iter().all(|column| !column.cells[row].is_null()))
            .collect();
        self.with_rows(&rows)
    }

    /// A new table where the missing values of `column` are `value`.
    ///
    /// ```
    /// # use dappr::prelude::*;
    /// # let mut sales = DTable::with_columns(&["units"]);
    /// # sales.push_row([None::<f64>]);
    /// let sales = sales.fill_missing("units", 0);
    /// # assert_eq!(sales.row(0).unwrap().number("units"), Some(0.0));
    /// ```
    pub fn fill_missing(&self, column: &str, value: impl Into<Cell>) -> DTable {
        let value = value.into();
        self.change_cells(column, |cells| {
            for cell in cells.iter_mut().filter(|cell| cell.is_null()) {
                *cell = value.clone();
            }
        })
    }

    /// A new table where each missing value of `column` takes the last value
    /// above it; missing values at the top stay missing. Handy for readings
    /// taken now and then.
    pub fn fill_forward(&self, column: &str) -> DTable {
        self.change_cells(column, |cells| {
            let mut last = Cell::Null;
            for cell in cells.iter_mut() {
                if cell.is_null() {
                    *cell = last.clone();
                } else {
                    last = cell.clone();
                }
            }
        })
    }

    fn change_cells(&self, column: &str, change: impl FnOnce(&mut Vec<Cell>)) -> DTable {
        let mut out = self.clone();
        if let Some(column) = out.columns.iter_mut().find(|c| c.name == column) {
            change(&mut column.cells);
        }
        out
    }

    /// A new table with the last `n` rows.
    pub fn tail(&self, n: usize) -> DTable {
        let rows = self.n_rows();
        self.slice(rows.saturating_sub(n), n)
    }

    /// A new table with up to `len` rows, starting at row `start` (0 is the
    /// first). Rows past the end are left out: a page of a table is
    /// `slice(page * size, size)`.
    pub fn slice(&self, start: usize, len: usize) -> DTable {
        let end = start.saturating_add(len).min(self.n_rows());
        let rows: Vec<usize> = (start.min(end)..end).collect();
        self.with_rows(&rows)
    }

    /// A new table with the rows of `other` after this table's. Columns are
    /// matched by name; a column only one table has is missing in the
    /// other's rows, and new columns go at the end.
    ///
    /// ```
    /// # use dappr::prelude::*;
    /// let mut march = DTable::with_columns(&["day", "units"]);
    /// march.push_row(("2026-03-31", 4));
    /// let mut april = DTable::with_columns(&["day", "units", "note"]);
    /// april.push_row(("2026-04-01", 6, "Easter"));
    /// let both = march.append(&april);
    /// assert_eq!(both.headers(), ["day", "units", "note"]);
    /// assert_eq!(both.n_rows(), 2);
    /// assert_eq!(both.get(0, "note"), Some(&Cell::Null));
    /// ```
    pub fn append(&self, other: &DTable) -> DTable {
        let (rows, other_rows) = (self.n_rows(), other.n_rows());
        let mut out = self.clone();
        for column in &mut out.columns {
            match other.column(&column.name) {
                Some(theirs) => column.cells.extend_from_slice(&theirs.cells),
                None => column.cells.resize(rows + other_rows, Cell::Null),
            }
        }
        for theirs in &other.columns {
            if self.column(&theirs.name).is_none() {
                let mut cells = vec![Cell::Null; rows];
                cells.extend_from_slice(&theirs.cells);
                out.columns.push(DColumn {
                    name: theirs.name.clone(),
                    cells,
                });
            }
        }
        out
    }

    /// A summary of each column of numbers, one row per column: `column`,
    /// `count` (values present), `mean`, `std`, `min`, `25%`, `50%` (the
    /// median), `75%` and `max`. Shown with `dapp.table(..)`, it is a
    /// first look at a new dataset.
    ///
    /// ```
    /// # use dappr::prelude::*;
    /// let mut readings = DTable::with_columns(&["sensor", "level"]);
    /// readings.push_row(("a", 1));
    /// readings.push_row(("b", 3));
    /// let summary = readings.describe();
    /// assert_eq!(summary.n_rows(), 1);
    /// assert_eq!(summary.row(0).unwrap().text("column"), Some("level"));
    /// assert_eq!(summary.row(0).unwrap().number("mean"), Some(2.0));
    /// ```
    pub fn describe(&self) -> DTable {
        let mut out = DTable::with_columns(&[
            "column", "count", "mean", "std", "min", "25%", "50%", "75%", "max",
        ]);
        for column in self.columns.iter().filter(|column| column.is_numeric()) {
            out.push_row(vec![
                Cell::from(column.name.as_str()),
                Cell::from(column.count()),
                Cell::from(column.mean()),
                Cell::from(column.std()),
                Cell::from(column.min()),
                Cell::from(column.quantile(0.25)),
                Cell::from(column.median()),
                Cell::from(column.quantile(0.75)),
                Cell::from(column.max()),
            ]);
        }
        out.title = self.title.clone();
        out
    }

    /// Turns a long table wide: one row per value of `index` (one column or
    /// several), and one column per value of `columns`, holding the
    /// `values` of the rows that have both. Repeats are added up (text: the
    /// first is kept); combinations with no row are missing.
    ///
    /// ```
    /// # use dappr::prelude::*;
    /// let mut long = DTable::with_columns(&["date", "crate", "downloads"]);
    /// long.push_row(("2026-03-01", "serde", 10));
    /// long.push_row(("2026-03-01", "tokio", 7));
    /// long.push_row(("2026-03-02", "serde", 12));
    /// let wide = long.pivot("date", "crate", "downloads");
    /// assert_eq!(wide.headers(), ["date", "serde", "tokio"]);
    /// assert_eq!(wide.row(0).unwrap().number("tokio"), Some(7.0));
    /// assert_eq!(wide.get(1, "tokio"), Some(&Cell::Null));
    /// ```
    ///
    /// New columns come in the order their value first appears; sort the
    /// table first for another order. To sum up the repeats another way,
    /// see [`pivot_with`](DTable::pivot_with).
    pub fn pivot(&self, index: impl IntoColumns, columns: &str, values: &str) -> DTable {
        self.spread(index, columns, &Agg::spread(values))
    }

    /// Like [`pivot`](DTable::pivot), with repeats summed up by `aggregate`,
    /// which names the values column: `Agg::mean("downloads")`,
    /// `Agg::count()`...
    ///
    /// ```
    /// # use dappr::prelude::*;
    /// # let mut sales = DTable::with_columns(&["region", "month", "price"]);
    /// # sales.push_row(("North", "Jan", 10.0));
    /// # sales.push_row(("North", "Jan", 14.0));
    /// let average = sales.pivot_with("region", "month", Agg::mean("price"));
    /// assert_eq!(average.row(0).unwrap().number("Jan"), Some(12.0));
    /// ```
    pub fn pivot_with(&self, index: impl IntoColumns, columns: &str, aggregate: Agg) -> DTable {
        self.spread(index, columns, &aggregate)
    }

    fn spread(&self, index: impl IntoColumns, columns: &str, aggregate: &Agg) -> DTable {
        let by = self.group_by(index);
        let index_columns = by.agg([]);
        let Some(spread) = self.column(columns) else {
            return index_columns;
        };
        if !aggregate.fits(self) {
            return index_columns;
        }
        // The new columns, in order of first appearance.
        let mut titles: Vec<String> = Vec::new();
        let mut at: HashMap<KeyCell, usize> = HashMap::new();
        for cell in spread.cells.iter().filter(|cell| !cell.is_null()) {
            at.entry(KeyCell::from(cell)).or_insert_with(|| {
                titles.push(cell.to_string());
                titles.len() - 1
            });
        }
        let mut out = index_columns;
        let mut cells: Vec<Vec<Cell>> = vec![Vec::with_capacity(by.groups.len()); titles.len()];
        for (_, rows) in &by.groups {
            let mut split: Vec<Vec<usize>> = vec![Vec::new(); titles.len()];
            for &row in rows {
                if let Some(&column) = at.get(&KeyCell::from(&spread.cells[row])) {
                    split[column].push(row);
                }
            }
            for (column, rows) in split.iter().enumerate() {
                cells[column].push(if rows.is_empty() {
                    Cell::Null
                } else {
                    aggregate.compute(self, rows)
                });
            }
        }
        // Names already used get a number, as `unique_name` does, with a set:
        // a pivot can make thousands of columns.
        let mut taken: HashSet<String> = out.headers().into_iter().collect();
        for (title, cells) in titles.into_iter().zip(cells) {
            let title = if taken.contains(&title) {
                (2..)
                    .map(|n| format!("{title}{n}"))
                    .find(|candidate| !taken.contains(candidate))
                    .expect("an unused name")
            } else {
                title
            };
            taken.insert(title.clone());
            out.columns.push(DColumn { name: title, cells });
        }
        out
    }

    /// Turns a wide table long: the columns not in `keep` become rows, with
    /// the column's name in a column called `name` and its cell in one
    /// called `value`. The opposite of [`pivot`](DTable::pivot), and the
    /// shape `series_by` charts want.
    ///
    /// ```
    /// # use dappr::prelude::*;
    /// let mut wide = DTable::with_columns(&["date", "serde", "tokio"]);
    /// wide.push_row(("2026-03-01", 10, 7));
    /// wide.push_row(("2026-03-02", 12, 9));
    /// let long = wide.unpivot("date", "crate", "downloads");
    /// assert_eq!(long.headers(), ["date", "crate", "downloads"]);
    /// assert_eq!(long.n_rows(), 4);
    /// // All of serde's rows, then all of tokio's.
    /// assert_eq!(long.row(1).unwrap().text("crate"), Some("serde"));
    /// assert_eq!(long.row(2).unwrap().number("downloads"), Some(7.0));
    /// ```
    pub fn unpivot(&self, keep: impl IntoColumns, name: &str, value: &str) -> DTable {
        let keep: Vec<String> = keep
            .into_columns()
            .into_iter()
            .filter(|title| self.column(title).is_some())
            .collect();
        let gathered: Vec<&DColumn> = self
            .columns
            .iter()
            .filter(|column| !keep.contains(&column.name))
            .collect();
        let rows = self.n_rows();
        let mut columns: Vec<DColumn> = keep
            .iter()
            .filter_map(|title| self.column(title))
            .map(|column| DColumn {
                name: column.name.clone(),
                cells: (0..gathered.len())
                    .flat_map(|_| column.cells.iter().cloned())
                    .collect(),
            })
            .collect();
        let name = unique_name(name, &keep);
        let value = unique_name(value, &[keep.clone(), vec![name.clone()]].concat());
        columns.push(DColumn {
            name,
            cells: gathered
                .iter()
                .flat_map(|column| std::iter::repeat_n(Cell::from(column.name.as_str()), rows))
                .collect(),
        });
        columns.push(DColumn {
            name: value,
            cells: gathered
                .iter()
                .flat_map(|column| column.cells.iter().cloned())
                .collect(),
        });
        DTable {
            title: self.title.clone(),
            columns,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table() -> DTable {
        let mut table = DTable::with_columns(&["day", "crate", "downloads"]);
        table.push_row(("Mon", "serde", Some(10.0)));
        table.push_row(("Mon", "tokio", Some(7.0)));
        table.push_row(("Tue", "serde", None::<f64>));
        table.push_row(("Tue", "serde", Some(12.0)));
        table.push_row(("Wed", "rand", Some(1.0)));
        table
    }

    fn column(table: &DTable, name: &str) -> Vec<Cell> {
        table
            .column(name)
            .map(|column| column.cells.clone())
            .unwrap_or_default()
    }

    #[test]
    fn columns_are_added_renamed_and_dropped() {
        let doubled = table().with_column("twice", |row| row.number("downloads").map(|n| n * 2.0));
        assert_eq!(doubled.headers(), ["day", "crate", "downloads", "twice"]);
        assert_eq!(doubled.get(0, "twice"), Some(&Cell::from(20.0)));
        let replaced = table().with_column("day", |row| row.index());
        assert_eq!(replaced.headers(), ["day", "crate", "downloads"]);
        assert_eq!(replaced.get(4, "day"), Some(&Cell::from(4)));

        let renamed = table().rename("crate", "name");
        assert_eq!(renamed.headers(), ["day", "name", "downloads"]);
        let onto = table().rename("crate", "day");
        assert_eq!(onto.headers(), ["day", "downloads"]);
        assert_eq!(onto.get(0, "day"), Some(&Cell::from("serde")));
        assert_eq!(table().rename("nope", "x"), table());

        assert_eq!(
            table().drop(&["crate", "nope"]).headers(),
            ["day", "downloads"]
        );
    }

    #[test]
    fn missing_values_are_dropped_or_filled() {
        assert_eq!(table().drop_missing("downloads").n_rows(), 4);
        assert_eq!(table().drop_missing(table().headers()).n_rows(), 4);
        assert_eq!(table().drop_missing("nope").n_rows(), 5);
        let zero = table().fill_missing("downloads", 0);
        assert_eq!(zero.get(2, "downloads"), Some(&Cell::from(0)));
        let forward = table().fill_forward("downloads");
        assert_eq!(forward.get(2, "downloads"), Some(&Cell::from(7.0)));
        let mut top = DTable::with_columns(&["v"]);
        top.push_row([None::<f64>]);
        top.push_row([Some(1.0)]);
        assert_eq!(top.fill_forward("v").get(0, "v"), Some(&Cell::Null));
    }

    #[test]
    fn slices_and_distinct_rows() {
        assert_eq!(
            column(&table().tail(2), "day"),
            [Cell::from("Tue"), Cell::from("Wed")]
        );
        assert_eq!(table().tail(10).n_rows(), 5);
        assert_eq!(
            column(&table().slice(1, 2), "crate"),
            [Cell::from("tokio"), Cell::from("serde")]
        );
        assert_eq!(table().slice(4, 10).n_rows(), 1);
        assert_eq!(table().slice(9, 2).n_rows(), 0);
        assert_eq!(table().slice(2, usize::MAX).n_rows(), 3);
        let twice = table().append(&table());
        assert_eq!(twice.n_rows(), 10);
        assert_eq!(twice.distinct(), table());
    }

    #[test]
    fn append_matches_columns_by_name() {
        let mut other = DTable::with_columns(&["crate", "stars"]);
        other.push_row(("axum", 3));
        let both = table().append(&other);
        assert_eq!(both.headers(), ["day", "crate", "downloads", "stars"]);
        assert_eq!(both.n_rows(), 6);
        assert_eq!(both.get(5, "crate"), Some(&Cell::from("axum")));
        assert_eq!(both.get(5, "day"), Some(&Cell::Null));
        assert_eq!(both.get(0, "stars"), Some(&Cell::Null));
        assert_eq!(DTable::new().append(&other), other);
    }

    #[test]
    fn describe_sums_up_the_number_columns() {
        let summary = table().describe();
        assert_eq!(
            summary.headers(),
            [
                "column", "count", "mean", "std", "min", "25%", "50%", "75%", "max"
            ]
        );
        assert_eq!(summary.n_rows(), 1);
        let row = summary.row(0).unwrap();
        assert_eq!(row.text("column"), Some("downloads"));
        assert_eq!(row.number("count"), Some(4.0));
        assert_eq!(row.number("mean"), Some(7.5));
        assert_eq!(row.number("min"), Some(1.0));
        assert_eq!(row.number("50%"), Some(8.5));
        assert_eq!(row.number("max"), Some(12.0));
    }

    #[test]
    fn pivot_spreads_and_unpivot_gathers() {
        let wide = table().pivot("day", "crate", "downloads");
        assert_eq!(wide.headers(), ["day", "serde", "tokio", "rand"]);
        assert_eq!(
            column(&wide, "serde"),
            [Cell::from(10.0), Cell::from(12.0), Cell::Null]
        );
        assert_eq!(
            column(&wide, "rand"),
            [Cell::Null, Cell::Null, Cell::from(1.0)]
        );

        let counts = table().pivot_with("day", "crate", Agg::count());
        assert_eq!(
            column(&counts, "serde"),
            [Cell::from(1), Cell::from(2), Cell::Null]
        );

        // Text values: the first is kept.
        let labels = table().pivot("day", "crate", "day");
        assert_eq!(labels.headers(), ["day", "serde", "tokio", "rand"]);
        assert_eq!(
            column(&labels, "tokio"),
            [Cell::from("Mon"), Cell::Null, Cell::Null]
        );

        // A value that clashes with an index column gets a number.
        let mut clash = DTable::with_columns(&["k", "c", "v"]);
        clash.push_row(("a", "k", 1));
        assert_eq!(clash.pivot("k", "c", "v").headers(), ["k", "k2"]);

        let long = wide.unpivot("day", "crate", "downloads");
        assert_eq!(long.headers(), ["day", "crate", "downloads"]);
        assert_eq!(long.n_rows(), 9);
        assert_eq!(column(&long, "crate")[3], Cell::from("tokio"));
        assert_eq!(long.drop_missing("downloads").n_rows(), 4);

        // Unknown columns leave the index alone.
        assert_eq!(table().pivot("day", "nope", "downloads").headers(), ["day"]);
        assert_eq!(table().pivot("day", "crate", "nope").headers(), ["day"]);
    }
}
