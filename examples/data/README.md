# Data: an orders explorer

The whole shape of a data app in one file: load a table, filter it from the sidebar, and show it with a few headline figures. Click a header to sort the table, and an order to see it in the sidebar.

**[Try it live](https://dappr.dev/examples/data/)**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="screenshot-dark.png">
  <img alt="Orders explorer: filters in the sidebar, with the order picked below them, three headline figures (60 orders, 211 units, 15.2K revenue) and the first page of the orders table, sorted by units" src="screenshot-light.png">
</picture>

## What it shows

- `DTable::from_csv` loads the orders; a computed `revenue` column is added to them.
- The app function returns a `Result`, so loading uses `?`: if the CSV cannot be read, the app stops and the page shows the error in an error notice, below the title.
- The sidebar's choices come from the data itself (`unique()` over a column).
- `in_address` keeps the region and the search text in the page's address (`?region=North&product=kettle`), so a link opens the explorer as it was shared.
- `computed!` recomputes the table from four inputs at once: region, search text, minimum units and returned orders.
- The table sorts by a column when its header is clicked, writes money with two decimals (`Format::Decimals(2)`), and `selected()` follows the order clicked, shown in the sidebar. `page_size(8)` shows 8 orders at a time.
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
let shown = computed!(region, search, min_units, hide_returned => {
    let search = search.trim().to_lowercase();
    orders.filter(|row| {
        (region == ALL_REGIONS || row.text("region") == Some(region.as_str()))
            && row
                .text("product")
                .is_some_and(|product| product.to_lowercase().contains(&search))
            && row.number("units") >= Some(min_units)
            && !(hide_returned && row.bool("returned") == Some(true))
    })
});

let [orders_col, units_col, revenue_col] = dapp.columns();
orders_col.metric("Orders", shown.map(|table| table.n_rows()));

// Click a header to sort by its column.
let table = dapp
    .table(&shown)
    .format("unit_price", Format::Decimals(2))
    .format("revenue", Format::Decimals(2))
    .page_size(8);

// The order clicked (or picked with the keyboard), in the sidebar.
let picked = table.selected();
sidebar.subheader("Order");
sidebar.text(computed!(picked, shown => {
    match picked.and_then(|index| shown.row(index)) {
        Some(order) => describe(&order),
        None => "Click an order to see it here.".to_string(),
    }
}));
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
