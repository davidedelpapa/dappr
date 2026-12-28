# Grouping, joining and reshaping

Raw data rarely has the shape a chart or a table wants. This chapter covers
the methods that get it there: totals and averages per group, weeks and
months, joining two tables, turning long tables wide and back, running totals
and moving averages, and the everyday tidying in between.

Every method returns a **new** table and leaves the original alone, so they
chain:

```rust
# use dappr::prelude::*;
# fn demo(downloads: DTable) {
let monthly = downloads
    .dates_to("date", Period::Month)          // 2026-03-17 → 2026-03-01
    .group_by(&["date", "crate"])
    .sum("downloads")
    .sort_by("date", false);
# let _ = monthly;
# }
```

In a running app, do the same inside `map`, and the result follows the data:
`let monthly = downloads.map(|t| t.dates_to(…).group_by(…).sum(…));`.

## Totals per group

`group_by` puts the rows in groups that share the values of one column, or
several. Then one call sums each group up into one row:

```rust
# use dappr::prelude::*;
# fn demo(orders: DTable) {
let units = orders.group_by("region").sum("units");            // region | units
let prices = orders.group_by("region").mean(&["price", "discount"]);
let pairs = orders.group_by(&["region", "product"]).count();   // region | product | count
# let _ = (units, prices, pairs);
# }
```

`count`, `sum`, `mean`, `median`, `min` and `max` are there as shortcuts. For
several at once, or anything else, use `agg` with a list of `Agg`s:

```rust
# use dappr::prelude::*;
# fn demo(downloads: DTable) {
let summary = downloads.group_by("crate").agg([
    Agg::count(),                                  // how many rows
    Agg::sum("downloads"),                         // named "downloads"
    Agg::mean("downloads").named("daily average"),
    Agg::max("downloads"),                         // "downloads_max": the name was taken
    Agg::min("date").named("since"),               // the earliest date
    Agg::quantile("downloads", 0.9),               // the 90th percentile
]);
# let _ = summary;
# }
```

| Aggregate | Gives |
|---|---|
| `Agg::count()` | how many rows the group has |
| `Agg::sum(col)` | the numbers added up (0 if none) |
| `Agg::mean(col)`, `Agg::median(col)` | the average, the middle number |
| `Agg::min(col)`, `Agg::max(col)` | the smallest and largest value: numbers, text, or dates written year first |
| `Agg::first(col)`, `Agg::last(col)` | the first and last value, in the table's order |
| `Agg::n_unique(col)` | how many different values |
| `Agg::std(col)` | the sample standard deviation |
| `Agg::quantile(col, q)` | the value below which a share `q` of the numbers fall |

Some details worth knowing:

- Groups come in the order their first row appears in the table. Sort the
  result for another order.
- Missing values are skipped by every aggregate (except `count`, which counts
  rows). A group whose keys are missing is a group of its own.
- Each result is named after its column, unless `.named(…)` says otherwise;
  when two would share a name, the later one gets its kind added
  (`downloads_max`).
- Unknown columns are skipped rather than failing.

### The whole table at once

`agg` on the table itself gives one row of totals:

```rust
# use dappr::prelude::*;
# fn demo(orders: DTable) {
let totals = orders.agg([Agg::count(), Agg::sum("units"), Agg::mean("price")]);
# let _ = totals;
# }
```

### The top rows of each group

`head` on a grouping keeps the first rows of each group, all columns kept.
Sort first, and it is the top of each group:

```rust
# use dappr::prelude::*;
# fn demo(crates: DTable) {
let top_three = crates
    .sort_by("downloads", true)
    .group_by("category")
    .head(3);
# let _ = top_three;
# }
```

For anything else per group, `apply` runs a function on each group's rows and
puts the results together; `tables()` hands over each group as a table of its
own.

## Weeks, months and years

`dates_to` rounds each date down to the start of its period, so the rows of a
week or a month share one date. Then group as usual:

```rust
# use dappr::prelude::*;
# fn demo(downloads: DTable) {
let weekly = downloads
    .dates_to("date", Period::Week)       // weeks start on Monday
    .group_by(&["date", "crate"])
    .sum("downloads");
# let _ = weekly;
# }
```

The periods are `Period::Day`, `Week`, `Month`, `Quarter` and `Year`. Dates
are written back year first (`2026-03-01`), which charts read as dates and
which sort correctly. Dates are read as charts read them (see
[Dates](charts.md#dates-on-the-x-axis)); cells that are not dates become
missing.

Dates written another way, such as `03/05/2026`, are read once with
`read_dates` and a format, then everything else works:

```rust
# use dappr::prelude::*;
# fn demo(sales: DTable) {
let sales = sales.read_dates("day", "%m/%d/%Y");   // 03/05/2026 → 2026-03-05
# let _ = sales;
# }
```

### Periods with no rows

Many sources leave out the days when nothing happened. A chart then draws
straight across the gap, and the change from one row to the next is not the
change from one week to the next. `fill_dates` adds a row for each period that
has none, between the first date and the last:

```rust
# use dappr::prelude::*;
# fn demo(weekly: DTable) {
let weekly = weekly
    .group_by("crate")
    .fill_dates("date", Period::Week)     // each crate gets the weeks it lacks
    .fill_missing("downloads", 0);        // with no downloads

let growth = weekly
    .group_by("crate")
    .with_window("growth", Window::pct_change("downloads"));
# let _ = growth;
# }
```

- An added row has its date, and the keys of its group. The other columns are
  missing, so you say what they hold: `fill_missing` for a count,
  `fill_forward` for a level such as a price or a stock.
- The rows come out in the order of their dates, oldest first. Rows that were
  there are not changed, so round the dates first with `dates_to`.
- For a table of one thing, or a wide one with a column for each, call it on
  the table: `weekly.fill_dates("date", Period::Week)`.

Each group is filled from its own first date to its own last, so a crate gets no
weeks from before its first release. If it has had no downloads lately, its last
weeks are missing too: `fill_dates_between` takes a start and an end, either of
them `None` to leave that one as it is.

```rust
# use dappr::prelude::*;
# fn demo(weekly: DTable) {
let weekly = weekly
    .group_by("crate")
    .fill_dates_between("date", Period::Week, None, "2026-12-21")
    .fill_missing("downloads", 0);
# let _ = weekly;
# }
```

## Joining two tables

When the details are in another table, join the two on a key column:

```rust
# use dappr::prelude::*;
# fn demo(crates: DTable, owners: DTable, yanked: DTable) {
let with_owners = crates.join(&owners, "crate");        // only crates with an owner
let all_crates = crates.left_join(&owners, "crate");    // every crate; missing owner if none
let everything = crates.outer_join(&yanked, "crate");   // every row of both

// Keys with different names: this table's, then the other's
let by_name = crates.left_join(&owners, ("crate", "crate_name"));

// Several keys: all must match
let per_year = crates.join(&targets(), &["crate", "year"]);
# let _ = (with_owners, all_crates, everything, by_name, per_year);
# }
# fn targets() -> DTable { DTable::new() }
```

- The result has this table's columns, then the other's, without its key
  columns. A column whose name is already used gets `_right` added.
- A row that matches several rows appears once for each.
- Missing keys never match, and keys compare as values: the number `7` does
  not match the text `"7"`.
- `left_join` is the usual way to add details: it never loses a row.

## Long and wide

Data often comes **long**, one row per measurement, which is what
[`series_by`](charts.md#one-series-per-value-comparing-what-was-picked) charts want:

| date | crate | downloads |
|---|---|---|
| 2026-03-01 | serde | 10 |
| 2026-03-01 | tokio | 7 |
| 2026-03-02 | serde | 12 |

A table for people to read is usually **wide**, one column per crate.
`pivot` goes from long to wide, and `unpivot` back:

```rust
# use dappr::prelude::*;
# fn demo(long: DTable) {
let wide = long.pivot("date", "crate", "downloads");
// date       | serde | tokio
// 2026-03-01 |    10 |     7
// 2026-03-02 |    12 |

let long_again = wide.unpivot("date", "crate", "downloads");
# let _ = long_again;
# }
```

`pivot(index, columns, values)` makes one row per value of `index` (one
column or several) and one column per value of `columns`. Rows that land in
the same cell are added up; a combination with no row is missing. To combine
them another way, `pivot_with` takes an aggregate:
`long.pivot_with("date", "crate", Agg::mean("downloads"))`.

`unpivot(keep, name, value)` keeps the `keep` columns and turns every other
column into rows, with the column's name under `name` and its cell under
`value`.

## Running totals, changes and moving averages

`with_window` adds a column worked out from each row and the rows above it.
The rows are taken in the table's order, so sort first:

```rust
# use dappr::prelude::*;
# fn demo(daily: DTable) {
let daily = daily
    .sort_by("date", false)
    .with_window("total", Window::cum_sum("downloads"))
    .with_window("weekly average", Window::rolling_mean("downloads", 7))
    .with_window("growth", Window::pct_change("downloads"));
# let _ = daily;
# }
```

On a grouping, it works within each group, and the rows stay where they are:

```rust
# use dappr::prelude::*;
# fn demo(downloads: DTable) {
let downloads = downloads
    .sort_by("date", false)
    .group_by("crate")
    .with_window("total so far", Window::cum_sum("downloads"));
# let _ = downloads;
# }
```

| Window | Gives |
|---|---|
| `Window::cum_sum(col)` | the running total |
| `Window::diff(col)` | the change from the row above |
| `Window::pct_change(col)` | the change from the row above, as a fraction of it |
| `Window::rolling_mean(col, n)`, `rolling_sum(col, n)` | the mean or sum of this row and the `n - 1` above it |
| `Window::lag(col, n)` | the value `n` rows above |
| `Window::rank(col, descending)` | the place in order: 1 for the smallest (or largest); ties share it |
| `Window::share(col)` | the row's number as a fraction of the whole column, or group |

Missing values give missing results; a running total carries on past them,
and a rolling window waits until it has `n` numbers. Fractions such as
`share` and `pct_change` read well with
`dapp.table(…).format("share", Format::Percent(1))`.

## Everyday tidying

```rust
# use dappr::prelude::*;
# fn demo(orders: DTable, april: DTable) {
// A column worked out from each row (replaced if the name exists)
let orders = orders.with_column("revenue", |row| {
    Some(row.number("units")? * row.number("unit_price")?)
});

let orders = orders.rename("unit_price", "price");
let orders = orders.drop(&["internal_id", "notes"]);       // the opposite of select

let orders = orders.drop_missing("price");                 // rows with a price
let orders = orders.fill_missing("discount", 0);           // missing → 0
let orders = orders.fill_forward("status");                // missing → the value above

let orders = orders.append(&april);                        // april's rows after these
let orders = orders.distinct();                            // each different row once

let last_week = orders.tail(7);
let second_page = orders.slice(50, 50);                    // rows 50 to 99
# let _ = (last_week, second_page);
# }
```

The `?` inside `with_column`'s closure makes a row with a missing value give a
missing result, rather than a wrong one. `append` matches columns by name, so
the two tables need not have the same columns.

## A first look at new data

`describe` sums up every column of numbers, one row each, ready for
`dapp.table`; `value_counts` counts how often each value of a column occurs:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp, orders: DTable) {
dapp.table(orders.describe());      // column | count | mean | std | min | 25% | 50% | 75% | max
dapp.table(orders.column("region").unwrap().value_counts());   // region | count
# }
```
