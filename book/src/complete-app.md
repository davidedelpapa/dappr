# A complete app, step by step

This chapter builds an **orders explorer**: a CSV of shop orders, filters in a
sidebar, headline figures, a table and two charts, all following the filters.
It is the `data` and `charts` examples of the repository, put together.

The data looks like this (`orders.csv`, 60 rows):

```text
order_id,date,region,product,units,unit_price,returned
1001,2026-03-05,North,Kettle,1,45.0,true
1002,2026-03-19,North,Espresso machine,8,249.0,false
1003,2026-04-14,West,Espresso machine,2,249.0,true
```

## Step 1: load the data

Ship the file with the app, load it, and add a computed column:

```rust
# use dappr::prelude::*;
const ORDERS_CSV: &str = include_str!("../orders.csv");

fn load_orders() -> Result<DTable, DataError> {
    let mut orders = DTable::from_csv(ORDERS_CSV)?;
    let revenue: Vec<Option<f64>> = orders
        .rows()
        .map(|row| Some(row.number("units")? * row.number("unit_price")?))
        .collect();
    orders.push_column(DColumn::from_values("revenue", revenue));
    Ok(orders)
}
```

Keeping the loading in its own function lets it use `?` at each step. The
app function returns a `Result` too, so a failure there becomes an [error
notice](notices.md#errors-from-the-app-function) on the page instead of a
blank screen:

```rust
# use dappr::prelude::*;
# fn load_orders() -> Result<DTable, DataError> { Ok(DTable::new()) }
#[dappr::main]
fn app(dapp: &Dapp) -> Result<(), DataError> {
    title!("Orders explorer");
    let orders = load_orders()?;
    # let _ = (dapp, orders);
    // … the rest of the app
    Ok(())
}
# fn main() {}
```

## Step 2: the inputs, in the sidebar

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp, orders: DTable) {
const ALL: &str = "All regions";

let sidebar = dapp.sidebar();
sidebar.subheader("Filters");

// The choices come from the data itself.
let mut regions = vec![ALL.to_string()];
if let Some(column) = orders.column("region") {
    regions.extend(column.unique().iter().map(|cell| cell.to_string()));
}
let region = sidebar.select("Region", &regions).value();
let search = sidebar.text_input("Product contains").placeholder("e.g. coffee").value();
let min_units = sidebar.slider("At least this many units", 1.0, 12.0, 1.0).value();
let hide_returned = sidebar.checkbox("Hide returned orders", false).value();
# let _ = (region, search, min_units, hide_returned);
# }
```

We keep only the `.value()` Signals: that is all the rest of the app needs.

## Step 3: one Signal for "the orders to show"

Every figure, table and chart below shows the *same* selection, so compute it
once:

```rust
# use dappr::prelude::*;
# const ALL: &str = "All regions";
# fn demo(orders: DTable, region: Signal<String>, search: Signal<String>, min_units: Signal<f64>, hide_returned: Signal<bool>) {
let shown = computed!(region, search, min_units, hide_returned => {
    let search = search.trim().to_lowercase();
    orders.filter(|row| {
        (region == ALL || row.text("region") == Some(region.as_str()))
            && row.text("product").is_some_and(|p| p.to_lowercase().contains(&search))
            && row.number("units") >= Some(min_units)
            && !(hide_returned && row.bool("returned") == Some(true))
    })
});
# let _ = shown;
# }
```

Change any filter and `shown` is recomputed; everything that uses it follows.

## Step 4: headline figures

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp, shown: Signal<DTable>) {
let [orders_col, units_col, revenue_col] = dapp.columns();
orders_col.metric("Orders", shown.map(|t| t.n_rows().to_string()));
units_col.metric(
    "Units",
    shown.map(|t| format_compact(t.column("units").map_or(0.0, DColumn::sum))),
);
revenue_col.metric(
    "Revenue",
    shown.map(|t| format_compact(t.column("revenue").map_or(0.0, DColumn::sum))),
);
# }
```

## Step 5: charts

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp, shown: Signal<DTable>) {
// Revenue per day: dates become a time axis.
let per_day = shown.map(|t| t.group_by("date").sum("revenue").sort_by("date", false));
dapp.area_chart(per_day, "date", "revenue").title("Revenue per day").height(240);

let [left, right] = dapp.columns();
let per_product = shown.map(|t| t.group_by("product").sum("revenue").sort_by("revenue", true));
left.bar_chart(per_product, "product", "revenue")
    .horizontal()
    .title("Revenue by product");
right.histogram(&shown, "revenue")
    .title("Order sizes")
    .x_label("Revenue of the order");
# }
```

## Step 6: the table, and the order clicked

Every table sorts by a column when its header is clicked, so the table needs
no inputs of its own. Money reads best with two decimals, and an order clicked
in the table is shown on its own, in the sidebar:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp, sidebar: Container, shown: Signal<DTable>) {
let table = dapp
    .table(&shown)
    .format("unit_price", Format::Decimals(2))
    .format("revenue", Format::Decimals(2));

// The row clicked, as its index in `shown`; `None` again when the filters
// change it.
let picked = table.selected();
sidebar.subheader("Order");
sidebar.text(computed!(picked, shown => {
    match picked.and_then(|index| shown.row(index)) {
        Some(order) => format!(
            "Order {}: {} \u{d7} {}",
            order.get("order_id").map(Cell::to_string).unwrap_or_default(),
            order.get("units").map(Cell::to_string).unwrap_or_default(),
            order.text("product").unwrap_or_default(),
        ),
        None => "Click an order to see it here.".to_string(),
    }
}));
# }
```

## The whole app

```rust
use dappr::prelude::*;

const ORDERS_CSV: &str = include_str!("../orders.csv");
const ALL: &str = "All regions";

fn load_orders() -> Result<DTable, DataError> {
    let mut orders = DTable::from_csv(ORDERS_CSV)?;
    let revenue: Vec<Option<f64>> = orders
        .rows()
        .map(|row| Some(row.number("units")? * row.number("unit_price")?))
        .collect();
    orders.push_column(DColumn::from_values("revenue", revenue));
    Ok(orders)
}

#[dappr::main]
fn app(dapp: &Dapp) -> Result<(), DataError> {
    title!("Orders explorer");
    let orders = load_orders()?;

    // Inputs
    let sidebar = dapp.sidebar();
    sidebar.subheader("Filters");
    let mut regions = vec![ALL.to_string()];
    if let Some(column) = orders.column("region") {
        regions.extend(column.unique().iter().map(|cell| cell.to_string()));
    }
    let region = sidebar.select("Region", &regions).value();
    let search = sidebar.text_input("Product contains").placeholder("e.g. coffee").value();
    let min_units = sidebar.slider("At least this many units", 1.0, 12.0, 1.0).value();
    let hide_returned = sidebar.checkbox("Hide returned orders", false).value();

    // The selection
    let shown = computed!(region, search, min_units, hide_returned => {
        let search = search.trim().to_lowercase();
        orders.filter(|row| {
            (region == ALL || row.text("region") == Some(region.as_str()))
                && row.text("product").is_some_and(|p| p.to_lowercase().contains(&search))
                && row.number("units") >= Some(min_units)
                && !(hide_returned && row.bool("returned") == Some(true))
        })
    });

    // Figures
    let [orders_col, units_col, revenue_col] = dapp.columns();
    orders_col.metric("Orders", shown.map(|t| t.n_rows().to_string()));
    units_col.metric(
        "Units",
        shown.map(|t| format_compact(t.column("units").map_or(0.0, DColumn::sum))),
    );
    revenue_col.metric(
        "Revenue",
        shown.map(|t| format_compact(t.column("revenue").map_or(0.0, DColumn::sum))),
    );

    // Charts
    let per_day = shown.map(|t| t.group_by("date").sum("revenue").sort_by("date", false));
    dapp.area_chart(per_day, "date", "revenue").title("Revenue per day").height(240);
    let [left, right] = dapp.columns();
    let per_product = shown.map(|t| t.group_by("product").sum("revenue").sort_by("revenue", true));
    left.bar_chart(per_product, "product", "revenue")
        .horizontal()
        .title("Revenue by product");
    right.histogram(&shown, "revenue")
        .title("Order sizes")
        .x_label("Revenue of the order");

    // Table, and the order clicked
    let table = dapp
        .table(&shown)
        .format("unit_price", Format::Decimals(2))
        .format("revenue", Format::Decimals(2));
    let picked = table.selected();
    sidebar.subheader("Order");
    sidebar.text(computed!(picked, shown => {
        match picked.and_then(|index| shown.row(index)) {
            Some(order) => format!(
                "Order {}: {} \u{d7} {}",
                order.get("order_id").map(Cell::to_string).unwrap_or_default(),
                order.get("units").map(Cell::to_string).unwrap_or_default(),
                order.text("product").unwrap_or_default(),
            ),
            None => "Click an order to see it here.".to_string(),
        }
    }));
    Ok(())
}
```

About 75 lines for a filterable dashboard. Things to try next:

- a "Reset filters" button that `set`s each input back (keep the fields, not
  just their values, for that);
- a `file_upload` so users can explore their own orders;
- a `delta` on the revenue figure comparing the selection with all orders.

For an app whose data comes from a web API while it runs, see [Rebuilding Crate
Pulse](crate-pulse.md).

![The orders explorer](images/complete-app.png)
