//! Values worked out from the rows around each row, in table order: running
//! totals, changes, moving averages, ranks and shares. See [`Window`].
//!
//! ```
//! use dappr::prelude::*;
//!
//! let mut downloads = DTable::with_columns(&["date", "crate", "downloads"]);
//! downloads.push_row(("2026-03-01", "serde", 10));
//! downloads.push_row(("2026-03-01", "tokio", 4));
//! downloads.push_row(("2026-03-02", "serde", 12));
//! downloads.push_row(("2026-03-02", "tokio", 6));
//!
//! // Per crate: the total so far, and the change from the day before.
//! let daily = downloads
//!     .group_by("crate")
//!     .with_window("so far", Window::cum_sum("downloads"))
//!     .group_by("crate")
//!     .with_window("change", Window::diff("downloads"));
//! assert_eq!(daily.row(3).unwrap().number("so far"), Some(10.0));
//! assert_eq!(daily.row(3).unwrap().number("change"), Some(2.0));
//! assert_eq!(daily.get(1, "change"), Some(&Cell::Null));
//! ```
use super::group::GroupBy;
use super::table::{Cell, DColumn, DTable};

/// A value worked out from a row and the rows before it (or all the rows of
/// its group), for [`DTable::with_window`] and [`GroupBy::with_window`].
///
/// The rows are taken in the table's order, so sort the table first (by
/// date, usually). Missing values give missing results; a running total
/// carries on past them.
#[derive(Debug, Clone, PartialEq)]
#[must_use = "a Window computes nothing until it is passed to `with_window`"]
pub struct Window {
    kind: Kind,
    column: String,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Kind {
    CumSum,
    Diff,
    PctChange,
    RollingMean(usize),
    RollingSum(usize),
    Lag(usize),
    Rank { descending: bool },
    Share,
}

impl Window {
    fn of(kind: Kind, column: &str) -> Window {
        Window {
            kind,
            column: column.to_string(),
        }
    }

    /// The running total: this row's number plus all those above it.
    pub fn cum_sum(column: &str) -> Window {
        Window::of(Kind::CumSum, column)
    }

    /// This row's number less the one in the row above.
    pub fn diff(column: &str) -> Window {
        Window::of(Kind::Diff, column)
    }

    /// The change from the row above, as a fraction of it: 0.25 is 25%
    /// more (show it with `Format::Percent`). Missing after a 0.
    pub fn pct_change(column: &str) -> Window {
        Window::of(Kind::PctChange, column)
    }

    /// The average of this row's number and the `n - 1` above it: a moving
    /// average, as `rolling_mean("downloads", 7)` for a week of days.
    /// Missing until there are `n` numbers in a row.
    pub fn rolling_mean(column: &str, n: usize) -> Window {
        Window::of(Kind::RollingMean(n.max(1)), column)
    }

    /// The sum of this row's number and the `n - 1` above it. Missing until
    /// there are `n` numbers in a row.
    pub fn rolling_sum(column: &str, n: usize) -> Window {
        Window::of(Kind::RollingSum(n.max(1)), column)
    }

    /// The value `n` rows above; missing in the first `n` rows.
    pub fn lag(column: &str, n: usize) -> Window {
        Window::of(Kind::Lag(n), column)
    }

    /// The row's place when the values are put in order: 1 for the
    /// smallest, or the largest with `descending`. Ties share the best
    /// place, and the next place is skipped (1, 2, 2, 4).
    pub fn rank(column: &str, descending: bool) -> Window {
        Window::of(Kind::Rank { descending }, column)
    }

    /// The row's number as a fraction of all the numbers of the column (or
    /// of the group): 0.25 is a quarter.
    pub fn share(column: &str) -> Window {
        Window::of(Kind::Share, column)
    }

    /// The results for `cells`, taken in order.
    fn compute(&self, cells: &[&Cell]) -> Vec<Cell> {
        let number = |at: usize| cells[at].as_f64();
        let rolling = |n: usize, finish: fn(f64, usize) -> f64| -> Vec<Cell> {
            (0..cells.len())
                .map(|at| {
                    if at + 1 < n {
                        return Cell::Null;
                    }
                    let window: Option<Vec<f64>> = (at + 1 - n..=at).map(number).collect();
                    window.map_or(Cell::Null, |numbers| {
                        Cell::Number(finish(numbers.iter().sum(), n))
                    })
                })
                .collect()
        };
        match self.kind {
            Kind::CumSum => {
                let mut total = 0.0;
                (0..cells.len())
                    .map(|at| match number(at) {
                        Some(n) => {
                            total += n;
                            Cell::Number(total)
                        }
                        None => Cell::Null,
                    })
                    .collect()
            }
            Kind::Diff | Kind::PctChange => (0..cells.len())
                .map(|at| {
                    let (Some(now), Some(before)) =
                        (number(at), at.checked_sub(1).and_then(number))
                    else {
                        return Cell::Null;
                    };
                    match self.kind {
                        Kind::Diff => Cell::Number(now - before),
                        _ if before == 0.0 => Cell::Null,
                        _ => Cell::Number((now - before) / before),
                    }
                })
                .collect(),
            Kind::RollingMean(n) => rolling(n, |sum, n| sum / n as f64),
            Kind::RollingSum(n) => rolling(n, |sum, _| sum),
            Kind::Lag(n) => (0..cells.len())
                .map(|at| {
                    at.checked_sub(n)
                        .map_or(Cell::Null, |before| cells[before].clone())
                })
                .collect(),
            Kind::Rank { descending } => {
                let mut order: Vec<usize> = (0..cells.len())
                    .filter(|&at| !cells[at].is_null())
                    .collect();
                order.sort_by(|&a, &b| {
                    let order = cells[a].compare(cells[b]);
                    if descending {
                        order.reverse()
                    } else {
                        order
                    }
                });
                let mut ranks = vec![Cell::Null; cells.len()];
                for (place, &at) in order.iter().enumerate() {
                    let tied = place > 0 && cells[order[place - 1]].compare(cells[at]).is_eq();
                    ranks[at] = if tied {
                        ranks[order[place - 1]].clone()
                    } else {
                        Cell::from(place + 1)
                    };
                }
                ranks
            }
            Kind::Share => {
                let total: f64 = cells.iter().filter_map(|cell| cell.as_f64()).sum();
                (0..cells.len())
                    .map(|at| match number(at) {
                        Some(n) if total != 0.0 => Cell::Number(n / total),
                        _ => Cell::Null,
                    })
                    .collect()
            }
        }
    }
}

/// `table` with a column `name` (replaced if it exists) holding `window`
/// worked out over each list of rows in `groups`.
fn with_window(table: &DTable, name: &str, window: &Window, groups: &[&[usize]]) -> DTable {
    let mut cells = vec![Cell::Null; table.n_rows()];
    if let Some(column) = table.column(&window.column) {
        for rows in groups {
            let values: Vec<&Cell> = rows.iter().map(|&row| &column.cells[row]).collect();
            for (&row, result) in rows.iter().zip(window.compute(&values)) {
                cells[row] = result;
            }
        }
    }
    let mut out = table.clone();
    match out.columns.iter_mut().find(|column| column.name == name) {
        Some(column) => column.cells = cells,
        None => out.columns.push(DColumn {
            name: name.to_string(),
            cells,
        }),
    }
    out
}

impl DTable {
    /// A new table with a column `name` (replaced if the table has one)
    /// holding a [`Window`] worked out down the whole table. For one per
    /// group, see [`GroupBy::with_window`].
    ///
    /// ```
    /// # use dappr::prelude::*;
    /// let mut days = DTable::with_columns(&["day", "visits"]);
    /// for (day, visits) in [("Mon", 10), ("Tue", 20), ("Wed", 30)] {
    ///     days.push_row((day, visits));
    /// }
    /// let days = days.with_window("average", Window::rolling_mean("visits", 2));
    /// assert_eq!(days.get(0, "average"), Some(&Cell::Null));
    /// assert_eq!(days.row(2).unwrap().number("average"), Some(25.0));
    /// ```
    pub fn with_window(&self, name: &str, window: Window) -> DTable {
        let rows: Vec<usize> = (0..self.n_rows()).collect();
        with_window(self, name, &window, &[&rows])
    }
}

impl GroupBy<'_> {
    /// The table with a column `name` (replaced if it has one) holding a
    /// [`Window`] worked out within each group: each crate's running total,
    /// each region's share. The rows stay where they are.
    ///
    /// ```
    /// # use dappr::prelude::*;
    /// let mut sales = DTable::with_columns(&["region", "units"]);
    /// sales.push_row(("North", 3));
    /// sales.push_row(("South", 5));
    /// sales.push_row(("North", 1));
    /// let sales = sales.group_by("region").with_window("share", Window::share("units"));
    /// assert_eq!(sales.row(0).unwrap().number("share"), Some(0.75));
    /// assert_eq!(sales.row(1).unwrap().number("share"), Some(1.0));
    /// ```
    pub fn with_window(&self, name: &str, window: Window) -> DTable {
        let groups: Vec<&[usize]> = self
            .groups
            .iter()
            .map(|(_, rows)| rows.as_slice())
            .collect();
        with_window(self.table, name, &window, &groups)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn results(values: &[Option<f64>], window: Window) -> Vec<Option<f64>> {
        let mut table = DTable::with_columns(&["v"]);
        for value in values {
            table.push_row([*value]);
        }
        let out = table.with_window("w", window);
        out.rows().map(|row| row.number("w")).collect()
    }

    const VALUES: [Option<f64>; 5] = [Some(2.0), Some(4.0), None, Some(5.0), Some(0.0)];

    #[test]
    fn running_totals_and_changes() {
        assert_eq!(
            results(&VALUES, Window::cum_sum("v")),
            [Some(2.0), Some(6.0), None, Some(11.0), Some(11.0)]
        );
        assert_eq!(
            results(&VALUES, Window::diff("v")),
            [None, Some(2.0), None, None, Some(-5.0)]
        );
        assert_eq!(
            results(&VALUES, Window::pct_change("v")),
            [None, Some(1.0), None, None, Some(-1.0)]
        );
        let after_zero = results(&[Some(0.0), Some(3.0)], Window::pct_change("v"));
        assert_eq!(after_zero, [None, None]);
        assert_eq!(
            results(&VALUES, Window::lag("v", 2)),
            [None, None, Some(2.0), Some(4.0), None]
        );
        assert_eq!(results(&VALUES, Window::lag("v", 0)), VALUES);
    }

    #[test]
    fn rolling_windows_need_n_numbers() {
        let values = [
            Some(1.0),
            Some(2.0),
            Some(3.0),
            None,
            Some(5.0),
            Some(6.0),
            Some(7.0),
        ];
        assert_eq!(
            results(&values, Window::rolling_mean("v", 2)),
            [None, Some(1.5), Some(2.5), None, None, Some(5.5), Some(6.5)]
        );
        assert_eq!(
            results(&values, Window::rolling_sum("v", 3)),
            [None, None, Some(6.0), None, None, None, Some(18.0)]
        );
        // A window of 0 is a window of 1.
        assert_eq!(results(&values, Window::rolling_sum("v", 0)), values);
    }

    #[test]
    fn ranks_and_shares() {
        let values = [Some(3.0), Some(1.0), None, Some(3.0), Some(2.0)];
        let rank = |descending| {
            let ranks: Vec<Option<f64>> = results(&values, Window::rank("v", descending));
            ranks
        };
        assert_eq!(
            rank(false),
            [Some(3.0), Some(1.0), None, Some(3.0), Some(2.0)]
        );
        assert_eq!(
            rank(true),
            [Some(1.0), Some(4.0), None, Some(1.0), Some(3.0)]
        );
        assert_eq!(
            results(&values, Window::share("v")),
            [
                Some(1.0 / 3.0),
                Some(1.0 / 9.0),
                None,
                Some(1.0 / 3.0),
                Some(2.0 / 9.0)
            ]
        );
        assert_eq!(
            results(&[Some(0.0), Some(0.0)], Window::share("v")),
            [None, None]
        );
    }

    #[test]
    fn text_can_be_ranked() {
        let mut names = DTable::with_columns(&["name"]);
        for name in ["b", "a", "c"] {
            names.push_row([name]);
        }
        let ranked = names.with_window("place", Window::rank("name", false));
        let places: Vec<Option<f64>> = ranked.rows().map(|row| row.number("place")).collect();
        assert_eq!(places, [Some(2.0), Some(1.0), Some(3.0)]);
    }

    #[test]
    fn windows_per_group_keep_the_rows_in_place() {
        let mut table = DTable::with_columns(&["k", "v"]);
        for (k, v) in [("a", 1), ("b", 10), ("a", 2), ("b", 20), ("a", 3)] {
            table.push_row((k, v));
        }
        let out = table
            .group_by("k")
            .with_window("total", Window::cum_sum("v"));
        let totals: Vec<Option<f64>> = out.rows().map(|row| row.number("total")).collect();
        assert_eq!(
            totals,
            [Some(1.0), Some(10.0), Some(3.0), Some(30.0), Some(6.0)]
        );
        assert_eq!(out.headers(), ["k", "v", "total"]);
        // A name in use is replaced; an unknown column gives missing values.
        let replaced = table.with_window("v", Window::lag("v", 1));
        assert_eq!(replaced.headers(), ["k", "v"]);
        assert_eq!(replaced.get(1, "v"), Some(&Cell::from(1)));
        let unknown = table.with_window("w", Window::cum_sum("nope"));
        assert_eq!(unknown.get(0, "w"), Some(&Cell::Null));
    }
}
