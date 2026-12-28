//! Grouping rows and summing them up: [`DTable::group_by`], [`GroupBy`] and
//! [`Agg`].
//!
//! ```
//! use dappr::prelude::*;
//!
//! let mut orders = DTable::with_columns(&["region", "units", "price"]);
//! orders.push_row(("North", 2, 10.0));
//! orders.push_row(("South", 5, 12.0));
//! orders.push_row(("North", 3, 14.0));
//!
//! // One row per region, with the units added up.
//! let units = orders.group_by("region").sum("units");
//! assert_eq!(units.row(0).unwrap().number("units"), Some(5.0));
//!
//! // Several aggregates in one table.
//! let summary = orders.group_by("region").agg([
//!     Agg::count(),
//!     Agg::sum("units"),
//!     Agg::mean("price").named("average price"),
//! ]);
//! assert_eq!(summary.headers(), ["region", "count", "units", "average price"]);
//! assert_eq!(summary.row(0).unwrap().number("average price"), Some(12.0));
//! ```
use super::table::{Cell, DColumn, DTable, IntoColumns, KeyCell, quantile, std_dev};
use std::collections::HashMap;

/// One way to sum up a column over the rows of a group, for
/// [`GroupBy::agg`] and [`DTable::agg`].
///
/// The result is named after its column (`Agg::count()` is `count`), unless
/// [`named`](Agg::named) says otherwise. When two would share a name, the
/// later one gets its kind added: `downloads_mean`.
///
/// Numbers are summed up from the cells that hold numbers; other cells are
/// skipped. `min`, `max`, `first`, `last` and `n_unique` work on any value,
/// so the earliest of a column of dates is its `min`.
#[derive(Debug, Clone, PartialEq)]
#[must_use = "an Agg computes nothing until it is passed to `agg`"]
pub struct Agg {
    kind: Kind,
    column: Option<String>,
    name: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Kind {
    Count,
    Sum,
    Mean,
    Median,
    Min,
    Max,
    First,
    Last,
    NUnique,
    Std,
    Quantile(f64),
    /// For [`DTable::pivot`]: the sum when there are numbers, else the
    /// first value.
    Spread,
}

impl Agg {
    fn of(kind: Kind, column: &str) -> Agg {
        Agg {
            kind,
            column: Some(column.to_string()),
            name: None,
        }
    }

    /// How many rows the group has, in a column named `count`.
    pub fn count() -> Agg {
        Agg {
            kind: Kind::Count,
            column: None,
            name: None,
        }
    }

    /// The numbers added up; 0 when there are none.
    pub fn sum(column: &str) -> Agg {
        Agg::of(Kind::Sum, column)
    }

    /// The average of the numbers; missing when there are none.
    pub fn mean(column: &str) -> Agg {
        Agg::of(Kind::Mean, column)
    }

    /// The middle number, or the mean of the two middle ones.
    pub fn median(column: &str) -> Agg {
        Agg::of(Kind::Median, column)
    }

    /// The smallest value: the lowest number, the first text in
    /// alphabetical order, the earliest date written year first.
    pub fn min(column: &str) -> Agg {
        Agg::of(Kind::Min, column)
    }

    /// The largest value, in the same order as [`min`](Agg::min).
    pub fn max(column: &str) -> Agg {
        Agg::of(Kind::Max, column)
    }

    /// The first value in the table's order, missing values skipped.
    pub fn first(column: &str) -> Agg {
        Agg::of(Kind::First, column)
    }

    /// The last value in the table's order, missing values skipped.
    pub fn last(column: &str) -> Agg {
        Agg::of(Kind::Last, column)
    }

    /// How many different values, missing values aside.
    pub fn n_unique(column: &str) -> Agg {
        Agg::of(Kind::NUnique, column)
    }

    /// The sample standard deviation of the numbers; missing with fewer than
    /// two.
    pub fn std(column: &str) -> Agg {
        Agg::of(Kind::Std, column)
    }

    /// The number below which a share `q` (0 to 1) of the numbers fall:
    /// `Agg::quantile("price", 0.9)` is the 90th percentile.
    pub fn quantile(column: &str, q: f64) -> Agg {
        Agg::of(Kind::Quantile(q), column)
    }

    pub(crate) fn spread(column: &str) -> Agg {
        Agg::of(Kind::Spread, column)
    }

    /// Names the result's column.
    pub fn named(mut self, name: &str) -> Agg {
        self.name = Some(name.to_string());
        self
    }

    /// The kind, as added to a name already taken.
    fn kind_name(&self) -> String {
        match self.kind {
            Kind::Count => "count".to_string(),
            Kind::Sum | Kind::Spread => "sum".to_string(),
            Kind::Mean => "mean".to_string(),
            Kind::Median => "median".to_string(),
            Kind::Min => "min".to_string(),
            Kind::Max => "max".to_string(),
            Kind::First => "first".to_string(),
            Kind::Last => "last".to_string(),
            Kind::NUnique => "n_unique".to_string(),
            Kind::Std => "std".to_string(),
            Kind::Quantile(q) => format!("q{q}"),
        }
    }

    /// The column's name in the result, given the names already taken.
    fn output_name(&self, taken: &[String]) -> String {
        if let Some(name) = &self.name {
            return name.clone();
        }
        let base = self.column.clone().unwrap_or_else(|| "count".to_string());
        if !taken.contains(&base) {
            return base;
        }
        unique_name(&format!("{base}_{}", self.kind_name()), taken)
    }

    /// Whether `table` has the column this needs.
    pub(crate) fn fits(&self, table: &DTable) -> bool {
        self.column
            .as_ref()
            .is_none_or(|column| table.column(column).is_some())
    }

    /// The result over `rows` of `table`, which [`fits`](Agg::fits).
    pub(crate) fn compute(&self, table: &DTable, rows: &[usize]) -> Cell {
        let Some(column) = self.column.as_ref().and_then(|column| table.column(column)) else {
            return Cell::from(rows.len());
        };
        let cells = &column.cells;
        let values = || {
            rows.iter()
                .map(|&row| &cells[row])
                .filter(|cell| !cell.is_null())
        };
        let numbers = || values().filter_map(Cell::as_f64).collect::<Vec<f64>>();
        let number = |value: Option<f64>| value.map_or(Cell::Null, Cell::Number);
        match self.kind {
            Kind::Count => Cell::from(rows.len()),
            Kind::Sum => Cell::Number(numbers().iter().sum()),
            Kind::Mean => {
                let numbers = numbers();
                number(
                    (!numbers.is_empty())
                        .then(|| numbers.iter().sum::<f64>() / numbers.len() as f64),
                )
            }
            Kind::Median => number(quantile(numbers(), 0.5)),
            Kind::Quantile(q) => number(quantile(numbers(), q)),
            Kind::Std => number(std_dev(&numbers())),
            Kind::Min => values()
                .min_by(|a, b| a.compare(b))
                .cloned()
                .unwrap_or(Cell::Null),
            Kind::Max => values()
                .max_by(|a, b| a.compare(b))
                .cloned()
                .unwrap_or(Cell::Null),
            Kind::First => values().next().cloned().unwrap_or(Cell::Null),
            Kind::Spread => match numbers() {
                numbers if numbers.is_empty() => values().next().cloned().unwrap_or(Cell::Null),
                numbers => Cell::Number(numbers.iter().sum()),
            },
            Kind::Last => values().next_back().cloned().unwrap_or(Cell::Null),
            Kind::NUnique => {
                let mut seen = std::collections::HashSet::new();
                Cell::from(
                    values()
                        .filter(|cell| seen.insert(KeyCell::from(*cell)))
                        .count(),
                )
            }
        }
    }
}

/// `name`, or `name2`, `name3`... the first not in `taken`.
pub(crate) fn unique_name(name: &str, taken: &[String]) -> String {
    if !taken.iter().any(|t| t == name) {
        return name.to_string();
    }
    (2..)
        .map(|n| format!("{name}{n}"))
        .find(|candidate| !taken.contains(candidate))
        .expect("an unused name")
}

/// The rows of a table, put in groups by the values of some columns. Made
/// by [`DTable::group_by`]; each method gives a new table.
///
/// Groups come in the order their first row appears in the table, and the
/// rows of a group keep the table's order. Rows whose keys are missing form
/// a group of their own.
pub struct GroupBy<'a> {
    pub(crate) table: &'a DTable,
    pub(crate) keys: Vec<String>,
    /// Each group's key values, and its rows.
    pub(crate) groups: Vec<(Vec<Cell>, Vec<usize>)>,
}

/// Shows the keys and how many groups there are:
/// `GroupBy { keys: ["region"], groups: 4 }`.
impl std::fmt::Debug for GroupBy<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GroupBy")
            .field("keys", &self.keys)
            .field("groups", &self.groups.len())
            .finish()
    }
}

impl DTable {
    /// Puts the rows in groups that share the values of `keys`: one column
    /// (`"region"`) or several (`&["region", "month"]`). Then sum each group
    /// up with [`count`](GroupBy::count), [`sum`](GroupBy::sum),
    /// [`mean`](GroupBy::mean) and the others, or several at once with
    /// [`agg`](GroupBy::agg).
    ///
    /// ```
    /// # use dappr::prelude::*;
    /// let mut orders = DTable::with_columns(&["region", "product", "units"]);
    /// orders.push_row(("North", "Tea", 2));
    /// orders.push_row(("South", "Tea", 5));
    /// orders.push_row(("North", "Tea", 3));
    /// orders.push_row(("North", "Cake", 1));
    ///
    /// let per_region = orders.group_by("region").sum("units");
    /// assert_eq!(per_region.n_rows(), 2);
    /// let per_pair = orders.group_by(&["region", "product"]).count();
    /// assert_eq!(per_pair.headers(), ["region", "product", "count"]);
    /// assert_eq!(per_pair.row(0).unwrap().number("count"), Some(2.0));
    /// ```
    ///
    /// Unknown columns are skipped; with no known column, the whole table is
    /// one group, as in [`DTable::agg`].
    pub fn group_by(&self, keys: impl IntoColumns) -> GroupBy<'_> {
        let keys: Vec<String> = keys
            .into_columns()
            .into_iter()
            .filter(|key| self.column(key).is_some())
            .collect();
        let columns: Vec<&DColumn> = keys.iter().filter_map(|key| self.column(key)).collect();
        let mut groups: Vec<(Vec<Cell>, Vec<usize>)> = Vec::new();
        if columns.is_empty() {
            groups.push((Vec::new(), (0..self.n_rows()).collect()));
        } else {
            let mut index: HashMap<Vec<KeyCell>, usize> = HashMap::new();
            for row in 0..self.n_rows() {
                let key: Vec<KeyCell> = columns
                    .iter()
                    .map(|column| KeyCell::from(&column.cells[row]))
                    .collect();
                match index.get(&key) {
                    Some(&at) => groups[at].1.push(row),
                    None => {
                        index.insert(key, groups.len());
                        let values = columns
                            .iter()
                            .map(|column| column.cells[row].clone())
                            .collect();
                        groups.push((values, vec![row]));
                    }
                }
            }
        }
        GroupBy {
            table: self,
            keys,
            groups,
        }
    }

    /// Sums up the whole table in one row, one column per aggregate.
    ///
    /// ```
    /// # use dappr::prelude::*;
    /// let mut orders = DTable::with_columns(&["units"]);
    /// orders.push_row([2]);
    /// orders.push_row([6]);
    /// let totals = orders.agg([Agg::count(), Agg::sum("units"), Agg::max("units")]);
    /// assert_eq!(totals.headers(), ["count", "units", "units_max"]);
    /// assert_eq!(totals.row(0).unwrap().number("units_max"), Some(6.0));
    /// ```
    pub fn agg(&self, aggregates: impl IntoIterator<Item = Agg>) -> DTable {
        self.group_by(Vec::<String>::new()).agg(aggregates)
    }
}

impl GroupBy<'_> {
    /// How many groups there are.
    pub fn n_groups(&self) -> usize {
        self.groups.len()
    }

    /// One row per group: its keys, then one column per aggregate. Unknown
    /// columns are skipped.
    pub fn agg(&self, aggregates: impl IntoIterator<Item = Agg>) -> DTable {
        let mut columns: Vec<DColumn> = self
            .keys
            .iter()
            .enumerate()
            .map(|(at, key)| DColumn {
                name: key.clone(),
                cells: self
                    .groups
                    .iter()
                    .map(|(values, _)| values[at].clone())
                    .collect(),
            })
            .collect();
        for aggregate in aggregates
            .into_iter()
            .filter(|aggregate| aggregate.fits(self.table))
        {
            let taken: Vec<String> = columns.iter().map(|column| column.name.clone()).collect();
            columns.push(DColumn {
                name: aggregate.output_name(&taken),
                cells: self
                    .groups
                    .iter()
                    .map(|(_, rows)| aggregate.compute(self.table, rows))
                    .collect(),
            });
        }
        DTable {
            title: self.table.title.clone(),
            columns,
        }
    }

    fn each(&self, columns: impl IntoColumns, make: fn(&str) -> Agg) -> DTable {
        let aggregates: Vec<Agg> = columns
            .into_columns()
            .iter()
            .map(|column| make(column))
            .collect();
        self.agg(aggregates)
    }

    /// How many rows each group has, in a `count` column.
    pub fn count(&self) -> DTable {
        self.agg([Agg::count()])
    }

    /// The numbers in each of `columns` added up, per group. Each keeps its
    /// column's name.
    pub fn sum(&self, columns: impl IntoColumns) -> DTable {
        self.each(columns, Agg::sum)
    }

    /// The average of the numbers in each of `columns`, per group.
    pub fn mean(&self, columns: impl IntoColumns) -> DTable {
        self.each(columns, Agg::mean)
    }

    /// The median of the numbers in each of `columns`, per group.
    pub fn median(&self, columns: impl IntoColumns) -> DTable {
        self.each(columns, Agg::median)
    }

    /// The smallest value in each of `columns`, per group.
    pub fn min(&self, columns: impl IntoColumns) -> DTable {
        self.each(columns, Agg::min)
    }

    /// The largest value in each of `columns`, per group.
    pub fn max(&self, columns: impl IntoColumns) -> DTable {
        self.each(columns, Agg::max)
    }

    /// The first `n` rows of each group, all columns kept, in the table's
    /// order. After a sort, the top `n` of each group:
    ///
    /// ```
    /// # use dappr::prelude::*;
    /// # let mut crates = DTable::with_columns(&["category", "crate", "downloads"]);
    /// # crates.push_row(("web", "axum", 10));
    /// let top_three = crates
    ///     .sort_by("downloads", true)
    ///     .group_by("category")
    ///     .head(3);
    /// # assert_eq!(top_three.n_rows(), 1);
    /// ```
    pub fn head(&self, n: usize) -> DTable {
        let mut rows: Vec<usize> = self
            .groups
            .iter()
            .flat_map(|(_, rows)| rows.iter().take(n).copied())
            .collect();
        rows.sort_unstable();
        self.table.with_rows(&rows)
    }

    /// Each group's rows as a table of its own, in the order of the groups.
    pub fn tables(&self) -> Vec<DTable> {
        self.groups
            .iter()
            .map(|(_, rows)| self.table.with_rows(rows))
            .collect()
    }

    /// Runs `change` on each group's rows, as a table of their own, and puts
    /// the results one after the other, as [`DTable::append`] does.
    ///
    /// ```
    /// # use dappr::prelude::*;
    /// # let mut downloads = DTable::with_columns(&["crate", "downloads"]);
    /// # downloads.push_row(("serde", 10));
    /// // Each crate's two busiest days.
    /// let busiest = downloads
    ///     .group_by("crate")
    ///     .apply(|days| days.sort_by("downloads", true).head(2));
    /// # assert_eq!(busiest.n_rows(), 1);
    /// ```
    pub fn apply(&self, mut change: impl FnMut(DTable) -> DTable) -> DTable {
        let mut out: Option<DTable> = None;
        for table in self.tables() {
            let changed = change(table);
            out = Some(match out {
                None => changed,
                Some(so_far) => so_far.append(&changed),
            });
        }
        out.unwrap_or_else(|| self.table.head(0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn orders() -> DTable {
        let mut table = DTable::with_columns(&["region", "product", "units", "date"]);
        table.push_row(("North", "Tea", Some(2.0), "2026-03-04"));
        table.push_row(("South", "Tea", Some(5.0), "2026-03-01"));
        table.push_row(("North", "Cake", None::<f64>, "2026-02-27"));
        table.push_row(("North", "Tea", Some(4.0), "2026-03-09"));
        table
    }

    fn numbers(table: &DTable, column: &str) -> Vec<Option<f64>> {
        table.rows().map(|row| row.number(column)).collect()
    }

    #[test]
    fn groups_come_in_order_of_first_appearance() {
        let orders = orders();
        let by_region = orders.group_by("region");
        assert_eq!(by_region.n_groups(), 2);
        let sums = by_region.sum("units");
        assert_eq!(sums.headers(), ["region", "units"]);
        assert_eq!(sums.get(0, "region"), Some(&Cell::from("North")));
        assert_eq!(numbers(&sums, "units"), [Some(6.0), Some(5.0)]);
        assert_eq!(
            numbers(&by_region.mean("units"), "units"),
            [Some(3.0), Some(5.0)]
        );
        assert_eq!(
            numbers(&by_region.median("units"), "units"),
            [Some(3.0), Some(5.0)]
        );
        assert_eq!(numbers(&by_region.count(), "count"), [Some(3.0), Some(1.0)]);
    }

    #[test]
    fn several_keys_and_several_aggregates() {
        let summary = orders().group_by(&["region", "product"]).agg([
            Agg::count(),
            Agg::sum("units"),
            Agg::mean("units"),
            Agg::min("date").named("first sale"),
            Agg::max("date"),
            Agg::first("units"),
            Agg::last("units"),
            Agg::n_unique("units"),
            Agg::std("units"),
            Agg::quantile("units", 0.25),
            Agg::sum("nope"),
        ]);
        assert_eq!(
            summary.headers(),
            [
                "region",
                "product",
                "count",
                "units",
                "units_mean",
                "first sale",
                "date",
                "units_first",
                "units_last",
                "units_n_unique",
                "units_std",
                "units_q0.25"
            ]
        );
        assert_eq!(summary.n_rows(), 3);
        let north_tea = summary.row(0).unwrap();
        assert_eq!(north_tea.number("count"), Some(2.0));
        assert_eq!(north_tea.text("first sale"), Some("2026-03-04"));
        assert_eq!(north_tea.text("date"), Some("2026-03-09"));
        assert_eq!(north_tea.number("units_first"), Some(2.0));
        assert_eq!(north_tea.number("units_last"), Some(4.0));
        assert_eq!(north_tea.number("units_q0.25"), Some(2.5));
        // A group with no numbers: a sum of 0, no mean, no spread.
        let north_cake = summary.row(2).unwrap();
        assert_eq!(north_cake.number("units"), Some(0.0));
        assert_eq!(north_cake.get("units_mean"), Some(&Cell::Null));
        assert_eq!(north_cake.get("units_first"), Some(&Cell::Null));
        assert_eq!(north_cake.number("units_n_unique"), Some(0.0));
        // One number has no spread.
        assert_eq!(summary.row(1).unwrap().get("units_std"), Some(&Cell::Null));
    }

    #[test]
    fn missing_keys_form_a_group_and_unknown_keys_are_skipped() {
        let mut table = DTable::with_columns(&["k", "v"]);
        table.push_row((Some("a"), 1));
        table.push_row((None::<&str>, 2));
        table.push_row((None::<&str>, 3));
        let sums = table.group_by("k").sum("v");
        assert_eq!(numbers(&sums, "v"), [Some(1.0), Some(5.0)]);
        assert_eq!(sums.get(1, "k"), Some(&Cell::Null));

        // Numbers group by value, whatever their sign of zero.
        let mut zeros = DTable::with_columns(&["k"]);
        zeros.push_row([0.0]);
        zeros.push_row([-0.0]);
        assert_eq!(zeros.group_by("k").n_groups(), 1);

        let whole = table.group_by(&["nope"]).sum("v");
        assert_eq!(whole.headers(), ["v"]);
        assert_eq!(numbers(&whole, "v"), [Some(6.0)]);
    }

    #[test]
    fn the_whole_table_in_one_row() {
        let totals = orders().agg([Agg::count(), Agg::sum("units"), Agg::mean("units")]);
        assert_eq!(totals.n_rows(), 1);
        assert_eq!(totals.headers(), ["count", "units", "units_mean"]);
        assert_eq!(numbers(&totals, "units_mean"), [Some(11.0 / 3.0)]);
        // An empty table still has its one row of totals.
        let empty = orders()
            .head(0)
            .agg([Agg::count(), Agg::sum("units"), Agg::mean("units")]);
        assert_eq!(numbers(&empty, "count"), [Some(0.0)]);
        assert_eq!(numbers(&empty, "units"), [Some(0.0)]);
        assert_eq!(empty.get(0, "units_mean"), Some(&Cell::Null));
    }

    #[test]
    fn an_empty_table_has_no_groups() {
        let empty = orders().head(0).group_by("region").sum("units");
        assert_eq!(empty.headers(), ["region", "units"]);
        assert_eq!(empty.n_rows(), 0);
    }

    #[test]
    fn a_key_summed_up_gets_its_kind_added() {
        let table = orders().group_by("units").count();
        assert_eq!(table.headers(), ["units", "count"]);
        let table = orders().group_by("units").sum("units");
        assert_eq!(table.headers(), ["units", "units_sum"]);
    }

    #[test]
    fn head_tables_and_apply_work_per_group() {
        let top = orders().sort_by("units", true).group_by("region").head(1);
        assert_eq!(numbers(&top, "units"), [Some(5.0), Some(4.0)]);
        let tables = orders().group_by("region").tables();
        assert_eq!(tables.len(), 2);
        assert_eq!(tables[0].n_rows(), 3);
        let firsts = orders().group_by("product").apply(|rows| rows.head(1));
        assert_eq!(firsts.n_rows(), 2);
        assert_eq!(firsts.headers(), orders().headers());
        let none = orders().head(0).group_by("region").apply(|rows| rows);
        assert_eq!(none.headers(), orders().headers());
    }
}
