# Charts

Each chart takes a table, the column for the x-axis, and the column to plot,
`"north"`, or a list of them, `&["north", "south"]`:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let sales = DTable::from_csv(
    "month,north,south\nJan,120,80\nFeb,150,95\nMar,90,140\nApr,200,130",
).unwrap();

dapp.line_chart(&sales, "month", &["north", "south"])
    .title("Units sold")
    .y_label("Units");
# }
```

![Line, stacked bar and area charts, a line per region from a table of orders, bar, scatter and histogram charts, two charts on log scales, and dates on a time axis](images/charts.png)

## Which chart

| Method | For |
|---|---|
| `line_chart` | change along an ordered x: time, steps, sizes |
| `area_chart` | the same, for an amount; best with one or two columns |
| `bar_chart` | comparing categories |
| `scatter_chart` | how two numeric columns relate |
| `histogram` | how one column's values are spread |

When the point is a single number, a chart is the wrong tool: use a
[headline figure](metric.md).

## Line and area

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp, sales: DTable) {
dapp.line_chart(&sales, "month", &["north", "south"]);
dapp.area_chart(&sales, "month", "north");    // lightly filled down to zero
# }
```

- A line chart's y-axis fits the data; an area chart's always includes zero.
- A missing value breaks the line, rather than drawing a guess across the gap.
- With two to four lines, each is named at its right end when there is room.
- Lines join the rows in table order: sort first if needed.

## Bar

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp, sales: DTable) {
dapp.bar_chart(&sales, "month", &["north", "south"]);             // side by side
dapp.bar_chart(&sales, "month", &["north", "south"]).stacked();   // parts of a whole
# }
```

Bars always start at zero. Negative values go below it (also when stacked).

### Sideways: `.horizontal()`

For long category names, or many categories, turn the chart on its side. It
grows taller to give every category a row:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp, orders: DTable) {
let per_product = orders
    .group_by("product").sum("revenue")
    .sort_by("revenue", true);
dapp.bar_chart(&per_product, "product", "revenue").horizontal();
# }
```

### Bars of totals

A bar chart draws one bar per row. To compare totals, add the rows up first
with `group_by` (see [Grouping, joining and reshaping](transform.md)):

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp, orders: DTable) {
let per_region = orders.group_by("region").sum("revenue");
dapp.bar_chart(&per_region, "region", "revenue").title("Revenue by region");
# }
```

## Scatter

One dot per row. Both the x column and the y columns must be numbers (or x
dates):

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp, orders: DTable) {
dapp.scatter_chart(&orders, "units", "revenue")
    .x_label("Units in the order")
    .y_label("Revenue");
# }
```

## Histogram

How one column's values are spread: the values are grouped into ranges, and
each bar counts the rows in its range.

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp, orders: DTable) {
dapp.histogram(&orders, "revenue")
    .bins(10)                      // roughly ten bars
    .x_label("Revenue of the order");
# }
```

Ranges are rounded to tidy numbers (0–250, 250–500, …), so the exact number of
bars can differ from what you ask.

## Options

Every chart takes these, chained:

| Option | Does |
|---|---|
| `.title("…")` | a title above the chart: text, or a Signal to follow |
| `.x_label("…")`, `.y_label("…")` | axis labels, the same; the y label usually names the unit |
| `.height(px)` | the height (default 320); the width always fits the page |
| `.stacked()` | bar charts: stack the series |
| `.horizontal()` | bar charts: sideways |
| `.bins(n)` | histograms: roughly how many bars |
| `.series_by("…")` | one series per value of a column ([below](#one-series-per-value-comparing-what-was-picked)) |
| `.series_order(&names)` | with `series_by`: the order of the series, and so their colours |
| `.log_y()`, `.log_x()` | log scales, for numbers that span powers of ten ([below](#numbers-that-span-powers-of-ten-log-scales)) |
| `.date_format("…")` | how dates on the x-axis are written ([below](#dates-on-the-x-axis)) |
| `.format(Format::…)` | how the values are written ([below](#how-the-values-are-written)) |
| `.show_data(false)` | no "Show data" table under the chart ([below](#what-every-chart-comes-with)) |

### How the values are written

`.format` takes the same [`Format`](data.md#searching-pages-headers-formats-links-and-clicks)s
as a table, and uses it wherever the chart writes a value: on their axis, in
the read-out and under "Show data".

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp, growth: DTable) {
dapp.line_chart(&growth, "week", "growth").format(Format::Percent(1));      // 4.8%
dapp.bar_chart(&growth, "crate", "downloads").format(Format::Compact);      // 41.6M
dapp.bar_chart(&growth, "crate", "price").format(Format::with(|n| format!("€{n:.2}")));
# }
```

Without it, the read-out and the table give the numbers in full. The axis has
round numbers, so it writes no more decimals than they need (`5%`), and
shortens large ones on its own (`40M`) whatever the format.

The format is for the values, not for what is on x. Numbers there get
thousands separators (`1,500`), unless they are years: when every x is a whole
number from 1000 to 2999, they are written plainly (`2026`), and no tick falls
in the middle of a year.

## Dates on the x-axis

When the x column holds dates, line, area and scatter charts place them on a
real time axis — a gap of nine days looks nine times as wide as a gap of one —
with ticks on round dates.

These forms are recognised on their own:

| Form | Example |
|---|---|
| year first | `2026-03-05`, `2026/03/05`, `2026-03` |
| dotted, day first | `05.03.2026` |
| month named | `5 Mar 2026`, `Mar 5, 2026`, `March 2026` |

The first two can carry a time after a space or a `T`: `2026-03-05 14:30`,
`05.03.2026 14:30:15`. A time ending in `Z` or an offset (`+01:00`, `-0500`)
is placed in UTC, so data logged in different time zones lines up; the
read-out still shows each date as it was written.

Slashed dates with the year last are *not* recognised, because `03/05/2026` is
the 5th of March in some countries and the 3rd of May in others. Say which:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp, visits: DTable) {
dapp.line_chart(&visits, "date", "visits").date_format("%m/%d/%Y");
# }
```

The format uses `%d` (day), `%m` (month number), `%b` (month name), `%Y`
(year), `%y` (two-digit year), `%H`, `%M`, `%S` (time). Bar charts always treat
dates as categories.

## Charts that follow the inputs

Like tables, charts accept a `Signal<DTable>` and redraw when it changes:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp, orders: DTable) {
let products = ["All", "Kettle", "Espresso machine"];
let product = dapp.select("Product", &products).value();

let selected = product.map(move |product| {
    orders.filter(|row| *product == "All" || row.text("product") == Some(*product))
});
let per_region = selected.map(|orders| orders.group_by("region").sum("revenue"));

dapp.bar_chart(&per_region, "region", "revenue");
dapp.histogram(&selected, "revenue");
# }
```

## One series per value: comparing what was picked

Data often comes with a row per date *and* per thing: downloads per day and
crate, sales per month and region. `.series_by(column)` draws one series per
value of that column, from the one `y` column:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let downloads = DTable::from_csv(
    "date,crate,downloads\n\
     2026-03-01,serde,410\n2026-03-01,tokio,250\n2026-03-01,rand,90\n\
     2026-03-02,serde,430\n2026-03-02,tokio,270\n2026-03-02,rand,95",
).unwrap();

// Which crates to compare: "serde, tokio".
let picked = dapp.text_input("Compare").with_value("serde, tokio");
let shown = picked.value().map(move |picked| {
    let names: Vec<&str> = picked.split(',').map(str::trim).collect();
    downloads.filter(|row| row.text("crate").is_some_and(|name| names.contains(&name)))
});

// One line per crate picked; the chart follows the picks.
dapp.line_chart(&shown, "date", "downloads")
    .series_by("crate")
    .title("Downloads per day");
# }
```

- **Order and colours:** the series come in the order their values first
  appear in the data, and take their colours in that order. After that, each
  keeps its colour for as long as the chart shows it: take one out, and the
  others stay as they were. A new one takes the first colour that is free.
- **An order of your own:** `.series_order(&names)` takes a list, or a Signal
  of one, and holds a colour for each name before it has any rows. Use it when
  every series is fetched on its own, as with
  [`fetch_tables`](loading.md#a-list-of-urls-fetch_tables): otherwise the colours depend on
  whose answer comes first.
- **Rows that share an x and a series are added together,** so a table of
  orders gives revenue per region and product without adding up first. On a
  scatter chart, each row stays a dot of its own.
- **Numbers and dates on x are put in order,** wherever they are in the data.
- **Gaps:** a line passes over a date where its series has no row, and breaks
  where a row's value is missing, as it does for a column.
- **Rows with no value** in the `series_by` column are left out.

It works on line, area, bar and scatter charts. The same limits apply: 8
series, or 3 on a scatter chart, and the chart says when it leaves some out.

## Numbers that span powers of ten: log scales

Downloads per crate run from a few dozen to hundreds of millions. On a plain
scale, all but the biggest few would be slivers. `.log_y()` puts the values on
a log scale, where each power of ten gets the same room:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let crates = DTable::from_csv(
    "crate,downloads,versions\n\
     anchor,312000000,148\ncobble,45200000,71\nhearth,38000,9\nlumen,48,1",
).unwrap();

dapp.bar_chart(&crates, "crate", "downloads")
    .horizontal()
    .log_y();

// Both axes on log scales: a straight line means one number grows as a
// power of the other.
dapp.scatter_chart(&crates, "versions", "downloads")
    .log_x()
    .log_y();
# }
```

- **`.log_y()` is for the values,** whichever way the chart lies: on sideways
  bars, it's the bars' length. **`.log_x()`** is for numbers on x: line, area
  and scatter charts, and histograms. Dates and the categories of a bar chart
  aren't numbers to scale, and ignore it.
- **Ticks** go at 1, 2 and 5 in each power of ten when they fit, and at powers
  of ten otherwise, written short (`10K`, `1M`). The read-out and the table
  keep the exact numbers.
- **Zero and below** have no place on a log scale. Those values are left out,
  and a note under the chart says how many.
- **Bars and areas** grow from the bottom of the axis, since there is no zero
  to grow from. Stacked bars still stack, but a segment's height then shows a
  ratio, not a share of the total.
- **Histograms with `.log_x()`** make ranges that are even on the log scale
  (1–10, 10–100, or finer), so a long tail of large values gets bars of its
  own.

## What every chart comes with

- **A legend**, when there is more than one series.
- **A read-out**: point anywhere on the chart to see the values at that
  position. The chart can also be focused with Tab and read with the arrow
  keys, `Home` and `End`.
- **"Show data"**: a table of exactly what is plotted, under every chart. It
  lets everyone read the values, also without a pointer or without telling the
  colours apart. If the page already shows the same values some other way, such
  as in a table of your own, `.show_data(false)` leaves it out.
- **Light and dark**: it follows the page's theme.
- **Colour-blind-safe colours**, in a fixed order: a column keeps its colour
  whatever the data is filtered to, and with `series_by`, so does a series for
  as long as it is shown.

The colour order is also why there is a limit: a line, area or bar chart draws
at most 8 series, and a scatter chart 3. Beyond that, colours can no longer be
told apart reliably, and the chart says which columns it left out.

For anything these charts cannot do, see [Bring your own drawing](drawing.md).
