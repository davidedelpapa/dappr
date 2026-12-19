# Data: an orders explorer

The whole shape of a data app in one file: load a table, filter it from the sidebar, and show it with a few headline figures.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="screenshot-dark.png">
  <img alt="Orders explorer: filters in the sidebar, three headline figures (60 orders, 211 units, 15.2K revenue) and the orders table" src="screenshot-light.png">
</picture>

## What it shows

- `DTable::from_csv` loads the orders; a computed `revenue` column is added to them.
- The app function returns a `Result`, so loading uses `?`: if the CSV cannot be read, the app stops and the page shows the error in an error notice, below the title.
- The sidebar's choices come from the data itself (`unique()` over a column).
- `in_address` keeps the region and the search text in the page's address (`?region=North&product=kettle`), so a link opens the explorer as it was shared.
- `computed!` recomputes the table from six inputs at once: region, search text, minimum units, returned orders, sort column and direction.
- `dapp.metric` shows headline figures that follow the filtered table, shortened with `format_compact`.

## The heart of it

From [`src/lib.rs`](src/lib.rs):

```rust
#[dappr::main]
fn app(dapp: &Dapp) -> Result<(), DataError> {
    title!("Orders explorer");

    // If the CSV cannot be read, the app stops here and the page shows the
    // error, below the title.
    let orders = load_orders()?;
    // … the inputs, in the sidebar …
```

Then the table to show, recomputed when any input changes, and figures
derived from it:

```rust
let shown = computed!(region, search, min_units, hide_returned, sort_by, descending => {
    let search = search.trim().to_lowercase();
    orders
        .filter(|row| {
            (region == ALL_REGIONS || row.text("region") == Some(region.as_str()))
                && row
                    .text("product")
                    .is_some_and(|product| product.to_lowercase().contains(&search))
                && row.number("units") >= Some(min_units)
                && !(hide_returned && row.bool("returned") == Some(true))
        })
        .sort_by(&sort_by, descending)
});

let [orders_col, units_col, revenue_col] = dapp.columns();
orders_col.metric("Orders", shown.map(|table| table.n_rows()));
dapp.table(&shown);
```

## Run it

From the repository root:

```bash
just example-data
```

Or from this folder, with [Trunk](https://trunkrs.dev/):

```bash
trunk serve --release
```

Then open <http://127.0.0.1:8080>. You need the `wasm32-unknown-unknown`
target (`rustup target add wasm32-unknown-unknown`) and Trunk.

---

Next: [Charts](../charts/) · [Loading data](../loading/) · [All examples](../)
