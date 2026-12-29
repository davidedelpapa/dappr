# Charts

Line, area, bar, scatter and histogram charts, drawn in Rust as SVG, with a legend, a read-out that follows the pointer, and a "Show data" table.

**[Try it live](https://dappr.dev/examples/charts/)**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="screenshot-dark.png">
  <img alt="Charts: a line chart of units sold per month in three regions, with the read-out open on August, above a stacked bar chart" src="screenshot-light.png">
</picture>

## What it shows

- Each chart takes a table, the x column and the columns to plot. Give it a `Signal<DTable>` and it redraws as the inputs change.
- `series_by("region")` draws a line per region from a table with a row per order, adding up each region's orders per month.
- Stacked and horizontal bars, a histogram with tidy ranges, and headline metrics with a change marked by an arrow and a sign, not only by colour.
- `log_y()` and `log_x()` put made-up download counts, from 48 to 312 million, on log scales: sideways bars, and a scatter chart with both axes on log scales.
- Dates on the x-axis get a time axis, however they are written: the last section reads `5 Mar 2026`, `05.03.2026`, times in two time zones, and US dates given a format.
- The read-out works with the arrow keys too, and colours are chosen to stay distinguishable for colour-blind readers.

## The heart of it

From [`src/lib.rs`](src/lib.rs):

```rust
dapp.line_chart(&monthly, "month", &["north", "south", "east"])
    .title("Units sold per month, by region")
    .y_label("Units");

// The same numbers as parts of a whole: stacked, the bar's height
// is the total and the segments are the regions.
dapp.bar_chart(&monthly, "month", &["north", "south", "east"])
    .stacked()
    .title("Units sold per month, all regions")
    .height(280);

// ...
// Bars compare totals, so first add up the orders of each region.
let by_region = selected.map(|orders| {
    orders
        .group_by("region").sum("revenue")
        .sort_by("region", false)
});
left.bar_chart(by_region, "region", "revenue")
    .title("Revenue by region")
    .height(280);
```

## Run it

From the repository root:

```bash
just example-charts
```

Or from this folder, with [Trunk](https://trunkrs.dev/):

```bash
trunk serve --release
```

Then open <http://127.0.0.1:8080>. You need the `wasm32-unknown-unknown`
target (`rustup target add wasm32-unknown-unknown`) and Trunk.

---

Next: [Charts from other crates](../chart_crates/) · [Data: an orders explorer](../data/) · [All examples](../)
