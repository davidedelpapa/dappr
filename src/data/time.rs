//! Dates in tables: rounding them to a [`Period`] with
//! [`DTable::dates_to`], and reading dates written in other ways with
//! [`DTable::read_dates`].
//!
//! Both write dates year first (`2026-03-01`), the form charts, sorting and
//! `min`/`max` read correctly.
//!
//! ```
//! use dappr::prelude::*;
//!
//! let mut downloads = DTable::with_columns(&["date", "crate", "downloads"]);
//! downloads.push_row(("2026-03-02", "serde", 10));
//! downloads.push_row(("2026-03-17", "serde", 12));
//! downloads.push_row(("2026-04-01", "serde", 9));
//!
//! let monthly = downloads
//!     .dates_to("date", Period::Month)
//!     .group_by(&["date", "crate"])
//!     .sum("downloads");
//! assert_eq!(monthly.n_rows(), 2);
//! assert_eq!(monthly.row(0).unwrap().text("date"), Some("2026-03-01"));
//! assert_eq!(monthly.row(0).unwrap().number("downloads"), Some(22.0));
//! ```
use super::table::{Cell, DTable};
use crate::charts::{
    civil_from_days, days_from_civil, parse_date, parse_date_with, written_offset,
};

/// A span of the calendar, for [`DTable::dates_to`].
///
/// More spans may be added in a minor release, so a `match` on it needs a
/// `_` arm.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Period {
    /// A day: times of day are dropped.
    Day,
    /// A week, starting on Monday.
    Week,
    /// A month, starting on the 1st.
    Month,
    /// A quarter: January, April, July or October 1st.
    Quarter,
    /// A year, starting on January 1st.
    Year,
}

impl Period {
    /// The first day of the period that holds `days` (since 1970-01-01).
    fn start(self, days: i64) -> i64 {
        let (year, month, _) = civil_from_days(days);
        match self {
            Period::Day => days,
            // 1970-01-01 was a Thursday, three days after a Monday.
            Period::Week => days - (days + 3).rem_euclid(7),
            Period::Month => days_from_civil(year, month, 1),
            Period::Quarter => days_from_civil(year, (month - 1) / 3 * 3 + 1, 1),
            Period::Year => days_from_civil(year, 1, 1),
        }
    }
}

/// `days` since 1970-01-01 written as `2026-03-05`, with the time of day
/// (`2026-03-05T14:30`, seconds only when there are some) if it has one.
fn iso(days: f64) -> String {
    let whole = days.floor();
    let (year, month, day) = civil_from_days(whole as i64);
    let date = format!("{year:04}-{month:02}-{day:02}");
    let seconds = ((days - whole) * 86_400.0).round() as u32;
    match seconds {
        0 => date,
        _ if seconds % 60 == 0 => format!("{date}T{:02}:{:02}", seconds / 3600, seconds / 60 % 60),
        _ => format!(
            "{date}T{:02}:{:02}:{:02}",
            seconds / 3600,
            seconds / 60 % 60,
            seconds % 60
        ),
    }
}

impl DTable {
    /// A new table where each date in `column` is the first day of its
    /// [`Period`]: `2026-03-17` is `2026-03-01` by month and `2026-03-16`
    /// (a Monday) by week. Then [`group_by`](DTable::group_by) the column to
    /// sum up each period.
    ///
    /// Dates are read as [`parse_date`] reads them, and each falls in the
    /// period of the day written: `2026-03-31T23:30-05:00` is in March.
    /// Cells that are not dates become missing.
    pub fn dates_to(&self, column: &str, period: Period) -> DTable {
        self.rewrite(column, |text| {
            let days = parse_date(text)? + f64::from(written_offset(text)) / 1440.0;
            Some(iso(period.start(days.floor() as i64) as f64))
        })
    }

    /// A new table where the dates in `column`, written as `format` says
    /// (see [`parse_date_with`]), are written year first: `03/05/2026` read
    /// with `"%m/%d/%Y"` becomes `2026-03-05`, which charts and
    /// [`dates_to`](DTable::dates_to) read. Times are kept:
    /// `2026-03-05T14:30`. Cells that don't match the format become
    /// missing.
    ///
    /// ```
    /// # use dappr::prelude::*;
    /// let mut sales = DTable::with_columns(&["day", "units"]);
    /// sales.push_row(("03/05/2026", 4));
    /// let sales = sales.read_dates("day", "%m/%d/%Y");
    /// assert_eq!(sales.row(0).unwrap().text("day"), Some("2026-03-05"));
    /// ```
    pub fn read_dates(&self, column: &str, format: &str) -> DTable {
        self.rewrite(column, |text| parse_date_with(text, format).map(iso))
    }

    fn rewrite(&self, column: &str, read: impl Fn(&str) -> Option<String>) -> DTable {
        let mut out = self.clone();
        if let Some(column) = out.columns.iter_mut().find(|c| c.name == column) {
            for cell in &mut column.cells {
                *cell = match cell {
                    Cell::Text(text) => read(text).map_or(Cell::Null, Cell::from),
                    _ => Cell::Null,
                };
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dates(cells: &[&str], period: Period) -> Vec<Cell> {
        let mut table = DTable::with_columns(&["date"]);
        for cell in cells {
            table.push_row([*cell]);
        }
        table
            .dates_to("date", period)
            .column("date")
            .unwrap()
            .cells()
            .to_vec()
    }

    #[test]
    fn dates_round_down_to_their_period() {
        let days = [
            "2026-03-17",
            "2026-03-15T23:59",
            "2026-01-01",
            "17 Mar 2026",
        ];
        let text = |list: &[&str]| list.iter().map(|d| Cell::from(*d)).collect::<Vec<_>>();
        assert_eq!(
            dates(&days, Period::Day),
            text(&["2026-03-17", "2026-03-15", "2026-01-01", "2026-03-17"])
        );
        // 2026-03-17 is a Tuesday, 2026-03-15 a Sunday, 2026-01-01 a Thursday.
        assert_eq!(
            dates(&days, Period::Week),
            text(&["2026-03-16", "2026-03-09", "2025-12-29", "2026-03-16"])
        );
        assert_eq!(
            dates(&days, Period::Month),
            text(&["2026-03-01", "2026-03-01", "2026-01-01", "2026-03-01"])
        );
        assert_eq!(
            dates(&days, Period::Quarter),
            text(&["2026-01-01", "2026-01-01", "2026-01-01", "2026-01-01"])
        );
        assert_eq!(
            dates(&["2026-11-30"], Period::Quarter),
            text(&["2026-10-01"])
        );
        assert_eq!(
            dates(&days, Period::Year),
            text(&["2026-01-01", "2026-01-01", "2026-01-01", "2026-01-01"])
        );
        // Before 1970 too.
        assert_eq!(dates(&["1969-12-31"], Period::Week), text(&["1969-12-29"]));
    }

    #[test]
    fn the_day_written_decides_the_period() {
        let late = dates(
            &["2026-03-31T23:30-05:00", "2026-04-01T00:30+02:00"],
            Period::Month,
        );
        assert_eq!(late, [Cell::from("2026-03-01"), Cell::from("2026-04-01")]);
    }

    #[test]
    fn what_is_not_a_date_becomes_missing() {
        let mut table = DTable::with_columns(&["date"]);
        table.push_row(["soon"]);
        table.push_row([None::<&str>]);
        table.push_row(["03/05/2026"]);
        let rounded = table.dates_to("date", Period::Month);
        assert_eq!(
            rounded.column("date").unwrap().cells(),
            [Cell::Null, Cell::Null, Cell::Null]
        );
        let mut numbers = DTable::with_columns(&["date"]);
        numbers.push_row([2026]);
        assert_eq!(
            numbers.dates_to("date", Period::Year).get(0, "date"),
            Some(&Cell::Null)
        );
        // An unknown column changes nothing.
        assert_eq!(table.dates_to("nope", Period::Day), table);
    }

    #[test]
    fn dates_in_other_forms_are_written_year_first() {
        let mut table = DTable::with_columns(&["when"]);
        table.push_row(["03/05/2026"]);
        table.push_row(["12/31/2025 18:05"]);
        table.push_row(["01/02/2026 07:00:09"]);
        table.push_row(["2026-03-05"]);
        let read = table.read_dates("when", "%m/%d/%Y %H:%M");
        assert_eq!(read.get(0, "when"), Some(&Cell::Null));
        assert_eq!(read.get(1, "when"), Some(&Cell::from("2025-12-31T18:05")));
        let read = table.read_dates("when", "%m/%d/%Y");
        assert_eq!(read.get(0, "when"), Some(&Cell::from("2026-03-05")));
        assert_eq!(read.get(3, "when"), Some(&Cell::Null));
        let read = table.read_dates("when", "%m/%d/%Y %H:%M:%S");
        assert_eq!(
            read.get(2, "when"),
            Some(&Cell::from("2026-01-02T07:00:09"))
        );
    }
}
