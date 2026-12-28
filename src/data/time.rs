//! Dates in tables: rounding them to a [`Period`] with
//! [`DTable::dates_to`], adding the periods that have no row with
//! [`DTable::fill_dates`], and reading dates written in other ways with
//! [`DTable::read_dates`].
//!
//! All write dates year first (`2026-03-01`), the form charts, sorting and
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
use super::group::GroupBy;
use super::table::{Cell, DColumn, DTable};
use crate::charts::{
    civil_from_days, days_from_civil, parse_date, parse_date_with, written_offset,
};

/// A span of the calendar, for [`DTable::dates_to`] and
/// [`DTable::fill_dates`].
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

    /// The first day of the period after the one that starts on `start`.
    fn after(self, start: i64) -> i64 {
        // At least as long as the longest one, and shorter than any two.
        let days = match self {
            Period::Day => 1,
            Period::Week => 7,
            Period::Month => 31,
            Period::Quarter => 92,
            Period::Year => 366,
        };
        self.start(start + days)
    }
}

/// The day and time written in `text`, in days since 1970-01-01, whatever
/// the offset from UTC: `2026-03-31T23:30-05:00` is on March 31st.
fn written_day(text: &str) -> Option<f64> {
    Some(parse_date(text)? + f64::from(written_offset(text)) / 1440.0)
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
            let day = written_day(text)?.floor() as i64;
            Some(iso(period.start(day) as f64))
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

    /// A new table with a row for each [`Period`] that has none, from the
    /// first date in `column` to the last. Many sources leave out the days
    /// when nothing happened, and without them a chart draws straight across
    /// the gap and [`Window::pct_change`](super::window::Window::pct_change)
    /// compares weeks that are not next to each other.
    ///
    /// An added row has the first day of its period in `column`, and every
    /// other column missing: say what goes there with
    /// [`fill_missing`](DTable::fill_missing) or
    /// [`fill_forward`](DTable::fill_forward).
    ///
    /// ```
    /// # use dappr::prelude::*;
    /// let mut weekly = DTable::with_columns(&["week", "downloads"]);
    /// weekly.push_row(("2026-03-02", 10));
    /// weekly.push_row(("2026-03-23", 12));
    ///
    /// let weekly = weekly
    ///     .fill_dates("week", Period::Week)
    ///     .fill_missing("downloads", 0);
    /// assert_eq!(weekly.n_rows(), 4);
    /// assert_eq!(weekly.row(1).unwrap().text("week"), Some("2026-03-09"));
    /// assert_eq!(weekly.row(1).unwrap().number("downloads"), Some(0.0));
    /// ```
    ///
    /// The rows come out in the order of their dates, oldest first, and those
    /// without a date last. None is changed: round the dates first, with
    /// [`dates_to`](DTable::dates_to), for one row per period.
    ///
    /// With several things in the table, such as crates, each needs dates of
    /// its own: see [`GroupBy::fill_dates`]. To begin earlier or end later
    /// than the data does, see [`fill_dates_between`](DTable::fill_dates_between).
    pub fn fill_dates(&self, column: &str, period: Period) -> DTable {
        self.fill_dates_between(column, period, None, None)
    }

    /// [`fill_dates`](DTable::fill_dates) from the period of the date `from`
    /// to that of `to`, for data that begins later or stops earlier. `None`
    /// leaves that end where the data has it, and so does text that is not a
    /// date. Rows outside the two are kept, and the periods up to them filled.
    ///
    /// ```
    /// # use dappr::prelude::*;
    /// let mut weekly = DTable::with_columns(&["week", "downloads"]);
    /// weekly.push_row(("2026-03-09", 10));
    ///
    /// // Up to the week of March 25th, a Wednesday.
    /// let weekly = weekly.fill_dates_between("week", Period::Week, None, "2026-03-25");
    /// assert_eq!(weekly.n_rows(), 3);
    /// assert_eq!(weekly.row(2).unwrap().text("week"), Some("2026-03-23"));
    /// ```
    pub fn fill_dates_between<'a>(
        &self,
        column: &str,
        period: Period,
        from: impl Into<Option<&'a str>>,
        to: impl Into<Option<&'a str>>,
    ) -> DTable {
        self.group_by(Vec::<String>::new())
            .fill_dates_between(column, period, from, to)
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

/// A row of the table [`GroupBy::fill_dates`] makes.
enum Line {
    /// This row of the table, as it is.
    Kept(usize),
    /// A new row in this group, for the period that starts on this day.
    Added(usize, i64),
}

impl GroupBy<'_> {
    /// [`DTable::fill_dates`] within each group: every crate gets a row for
    /// each week it has none, from its own first week to its own last. An
    /// added row has the group's keys and its date, and the other columns
    /// missing. The groups come one after the other.
    ///
    /// ```
    /// # use dappr::prelude::*;
    /// let mut weekly = DTable::with_columns(&["week", "crate", "downloads"]);
    /// weekly.push_row(("2026-03-02", "serde", 10));
    /// weekly.push_row(("2026-03-02", "tokio", 7));
    /// weekly.push_row(("2026-03-16", "serde", 12));
    ///
    /// let weekly = weekly
    ///     .group_by("crate")
    ///     .fill_dates("week", Period::Week)
    ///     .fill_missing("downloads", 0);
    /// assert_eq!(weekly.n_rows(), 4); // serde has a row for March 9th
    /// assert_eq!(weekly.row(1).unwrap().text("crate"), Some("serde"));
    /// ```
    pub fn fill_dates(&self, column: &str, period: Period) -> DTable {
        self.fill_dates_between(column, period, None, None)
    }

    /// [`DTable::fill_dates_between`] within each group, so that they all
    /// cover the same dates.
    pub fn fill_dates_between<'a>(
        &self,
        column: &str,
        period: Period,
        from: impl Into<Option<&'a str>>,
        to: impl Into<Option<&'a str>>,
    ) -> DTable {
        let Some(dates) = self.table.column(column) else {
            return self.table.clone();
        };
        let start = |day: f64| period.start(day.floor() as i64);
        let bound = |date: Option<&str>| date.and_then(written_day).map(start);
        let (from, to) = (bound(from.into()), bound(to.into()));

        let mut lines: Vec<Line> = Vec::with_capacity(self.table.n_rows());
        for (group, (_, rows)) in self.groups.iter().enumerate() {
            let day = |row: usize| dates.cells[row].as_str().and_then(written_day);
            let mut dated: Vec<(f64, usize)> = rows
                .iter()
                .filter_map(|&row| Some((day(row)?, row)))
                .collect();
            // Stable: rows with the same date keep their order.
            dated.sort_by(|(a, _), (b, _)| a.total_cmp(b));

            let first = dated.first().map(|(day, _)| start(*day));
            let last = dated.last().map(|(day, _)| start(*day));
            let first = first.into_iter().chain(from).min();
            let last = last.into_iter().chain(to).max();
            if let (Some(first), Some(last)) = (first, last) {
                let mut dated = dated.into_iter().peekable();
                let mut period_start = first;
                while period_start <= last {
                    let next = period.after(period_start);
                    let before = lines.len();
                    while let Some((_, row)) = dated.next_if(|(day, _)| *day < next as f64) {
                        lines.push(Line::Kept(row));
                    }
                    if lines.len() == before {
                        lines.push(Line::Added(group, period_start));
                    }
                    period_start = next;
                }
            }
            let undated = rows.iter().filter(|&&row| day(row).is_none());
            lines.extend(undated.map(|&row| Line::Kept(row)));
        }

        let columns = self.table.columns.iter().map(|source| {
            let key = self.keys.iter().position(|key| *key == source.name);
            let cell = |line: &Line| match line {
                Line::Kept(row) => source.cells[*row].clone(),
                Line::Added(_, day) if source.name == column => Cell::from(iso(*day as f64)),
                Line::Added(group, _) => {
                    key.map_or(Cell::Null, |key| self.groups[*group].0[key].clone())
                }
            };
            DColumn {
                name: source.name.clone(),
                cells: lines.iter().map(cell).collect(),
            }
        });
        DTable {
            title: self.table.title.clone(),
            columns: columns.collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each row's cells as text, "-" for a missing one.
    fn lines(table: &DTable) -> Vec<String> {
        let text = |cell: &Cell| match cell {
            Cell::Null => "-".to_string(),
            other => other.to_string(),
        };
        (0..table.n_rows())
            .map(|row| {
                let cells = table.columns().iter().map(|c| text(&c.cells()[row]));
                cells.collect::<Vec<_>>().join(" ")
            })
            .collect()
    }

    fn filled(dates: &[&str], period: Period) -> Vec<String> {
        let mut table = DTable::with_columns(&["date"]);
        for date in dates {
            table.push_row([*date]);
        }
        lines(&table.fill_dates("date", period))
    }

    #[test]
    fn missing_periods_get_a_row() {
        assert_eq!(
            filled(&["2026-02-27", "2026-03-02"], Period::Day),
            ["2026-02-27", "2026-02-28", "2026-03-01", "2026-03-02"]
        );
        // Over the turn of the year, and a leap day.
        assert_eq!(
            filled(&["2025-12-22", "2026-01-12"], Period::Week),
            ["2025-12-22", "2025-12-29", "2026-01-05", "2026-01-12"]
        );
        let days = filled(&["2024-01-01", "2024-12-31"], Period::Day);
        assert_eq!((days.len(), days[59].as_str()), (366, "2024-02-29"));
        assert_eq!(
            filled(&["2025-11-01", "2026-03-01"], Period::Month),
            [
                "2025-11-01",
                "2025-12-01",
                "2026-01-01",
                "2026-02-01",
                "2026-03-01"
            ]
        );
        assert_eq!(
            filled(&["2025-07-01", "2026-04-01"], Period::Quarter),
            ["2025-07-01", "2025-10-01", "2026-01-01", "2026-04-01"]
        );
        assert_eq!(
            filled(&["1968-01-01", "1971-01-01"], Period::Year),
            ["1968-01-01", "1969-01-01", "1970-01-01", "1971-01-01"]
        );
        // Every month and quarter of 30 years, each once and in order.
        for (period, count) in [(Period::Month, 361), (Period::Quarter, 121)] {
            let all = filled(&["1995-01-01", "2025-01-01"], period);
            assert_eq!(all.len(), count);
            assert!(all.is_sorted() && all.iter().all(|day| day.ends_with("-01")));
        }
        // Nothing to fill.
        assert_eq!(filled(&["2026-03-02"], Period::Day), ["2026-03-02"]);
        assert_eq!(filled(&["soon"], Period::Day), ["soon"]);
        assert!(filled(&[], Period::Day).is_empty());
    }

    #[test]
    fn rows_are_put_in_order_and_kept_as_they_are() {
        let mut table = DTable::with_columns(&["date", "n"]);
        table.push_row(("2026-03-18T09:00", 1));
        table.push_row((None::<&str>, 2));
        table.push_row(("5 Mar 2026", 3));
        table.push_row(("2026-03-17T23:30-05:00", 4));
        table.push_row(("2026-03-05", 5));
        assert_eq!(
            lines(&table.fill_dates("date", Period::Week)),
            [
                "5 Mar 2026 3",
                "2026-03-05 5",
                "2026-03-09 -",
                "2026-03-17T23:30-05:00 4",
                "2026-03-18T09:00 1",
                "- 2",
            ]
        );
        // An unknown column changes nothing.
        assert_eq!(table.fill_dates("nope", Period::Day), table);
    }

    #[test]
    fn a_start_and_an_end_reach_past_the_data() {
        let mut table = DTable::with_columns(&["month", "n"]);
        table.push_row(("2026-03-01", 1));
        let between = |from: Option<&str>, to: Option<&str>| {
            lines(&table.fill_dates_between("month", Period::Month, from, to))
        };
        assert_eq!(
            between(Some("2026-01-20"), Some("2026-04-02")),
            [
                "2026-01-01 -",
                "2026-02-01 -",
                "2026-03-01 1",
                "2026-04-01 -"
            ]
        );
        assert_eq!(
            between(Some("2026-02-01"), None),
            ["2026-02-01 -", "2026-03-01 1"]
        );
        // Rows outside are kept, and what is not a date is no end at all.
        assert_eq!(
            between(Some("2026-05-01"), Some("2026-01-01")),
            ["2026-03-01 1"]
        );
        assert_eq!(between(Some("soon"), None), ["2026-03-01 1"]);
        // No data yet: two ends are enough, one is not.
        table = table.head(0);
        let between = |from: Option<&str>, to: Option<&str>| {
            lines(&table.fill_dates_between("month", Period::Month, from, to))
        };
        assert_eq!(
            between(Some("2026-01-01"), Some("2026-02-01")),
            ["2026-01-01 -", "2026-02-01 -"]
        );
        assert!(between(Some("2026-01-01"), None).is_empty());
    }

    #[test]
    fn each_group_gets_dates_of_its_own() {
        let mut table = DTable::with_columns(&["n", "week", "crate"]);
        table.push_row((1, "2026-03-16", "serde"));
        table.push_row((2, "2026-03-09", "tokio"));
        table.push_row((3, "2026-03-02", "serde"));
        table.push_row((4, "2026-03-23", "tokio"));
        let crates = table.group_by("crate");
        assert_eq!(
            lines(&crates.fill_dates("week", Period::Week)),
            [
                "3 2026-03-02 serde",
                "- 2026-03-09 serde",
                "1 2026-03-16 serde",
                "2 2026-03-09 tokio",
                "- 2026-03-16 tokio",
                "4 2026-03-23 tokio",
            ]
        );
        let same = crates.fill_dates_between("week", Period::Week, "2026-03-02", "2026-03-23");
        assert_eq!(same.n_rows(), 8);
        assert_eq!(
            lines(&same)[3..5],
            ["- 2026-03-23 serde", "- 2026-03-02 tokio"]
        );
        assert_eq!(same.headers(), ["n", "week", "crate"]);
        assert_eq!(crates.fill_dates("nope", Period::Week), table);
    }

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
