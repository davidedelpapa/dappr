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

Keeping the loading in its own function lets it use `?`. In `run`, a failure
becomes a message on the page instead of a blank screen:

```rust
# use dappr::prelude::*;
# use wasm_bindgen::prelude::*;
# fn load_orders() -> Result<DTable, DataError> { Ok(DTable::new()) }
#[wasm_bindgen(start)]
pub fn run() {
    dapp!(dapp, {
        text!("Orders explorer", _title);
        let orders = match load_orders() {
            Ok(orders) => orders,
            Err(error) => {
                dapp.p_static(&format!("Could not load the orders: {error}"));
                return;
            }
        };
        # let _ = orders;
        // … the rest of the app
    });
}
```

## Step 2: the inputs, in the sidebar

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp, orders: DTable) {
const ALL: &str = "All regions";

let sidebar = dapp.sidebar();
sidebar.h4_static("Filters");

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
let per_day = shown.map(|t| t.sum_by("date", &["revenue"]).sort_by("date", false));
dapp.area_chart(per_day, "date", &["revenue"]).title("Revenue per day").height(240);

let [left, right] = dapp.columns();
let per_product = shown.map(|t| t.sum_by("product", &["revenue"]).sort_by("revenue", true));
left.bar_chart(per_product, "product", &["revenue"])
    .horizontal()
    .title("Revenue by product");
right.histogram(&shown, "revenue")
    .title("Order sizes")
    .x_label("Revenue of the order");
# }
```

## Step 6: the table, with a choice of order

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp, sidebar: Container, orders: DTable, shown: Signal<DTable>) {
sidebar.h4_static("Order");
let sort_by = sidebar.select("Sort by", &orders.headers()).value();
let descending = sidebar.switch("Largest first", false).value();

let sorted = computed!(shown, sort_by, descending => shown.sort_by(&sort_by, descending));
dapp.table(&sorted);
# }
```

## The whole app

```rust
use dappr::prelude::*;
use wasm_bindgen::prelude::*;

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

#[wasm_bindgen(start)]
pub fn run() {
    dapp!(dapp, {
        text!("Orders explorer", _title);
        let orders = match load_orders() {
            Ok(orders) => orders,
            Err(error) => {
                dapp.p_static(&format!("Could not load the orders: {error}"));
                return;
            }
        };

        // Inputs
        let sidebar = dapp.sidebar();
        sidebar.h4_static("Filters");
        let mut regions = vec![ALL.to_string()];
        if let Some(column) = orders.column("region") {
            regions.extend(column.unique().iter().map(|cell| cell.to_string()));
        }
        let region = sidebar.select("Region", &regions).value();
        let search = sidebar.text_input("Product contains").placeholder("e.g. coffee").value();
        let min_units = sidebar.slider("At least this many units", 1.0, 12.0, 1.0).value();
        let hide_returned = sidebar.checkbox("Hide returned orders", false).value();
        sidebar.h4_static("Order");
        let sort_by = sidebar.select("Sort by", &orders.headers()).value();
        let descending = sidebar.switch("Largest first", false).value();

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
        let per_day = shown.map(|t| t.sum_by("date", &["revenue"]).sort_by("date", false));
        dapp.area_chart(per_day, "date", &["revenue"]).title("Revenue per day").height(240);
        let [left, right] = dapp.columns();
        let per_product = shown.map(|t| t.sum_by("product", &["revenue"]).sort_by("revenue", true));
        left.bar_chart(per_product, "product", &["revenue"])
            .horizontal()
            .title("Revenue by product");
        right.histogram(&shown, "revenue")
            .title("Order sizes")
            .x_label("Revenue of the order");

        // Table
        let sorted = computed!(shown, sort_by, descending => shown.sort_by(&sort_by, descending));
        dapp.table(&sorted);
    });
}
```

About 80 lines for a filterable dashboard. Things to try next:

- a "Reset filters" button that `set`s each input back (keep the fields, not
  just their values, for that);
- a `file_upload` so users can explore their own orders;
- a `delta` on the revenue figure comparing the selection with all orders.

![The orders explorer](images/complete-app.png)
