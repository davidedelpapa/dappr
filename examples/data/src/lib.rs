//! # Data example: an orders explorer
//!
//! The whole shape of a data app in one file:
//!
//! 1. load a table (`DTable::from_csv`); if that fails, `?` stops the app
//!    and the error is shown on the page,
//! 2. put inputs in the sidebar,
//! 3. compute the table to show from the inputs (`computed!`),
//! 4. show it (`dapp.table`) along with a few numbers derived from it.
//!
//! Click a column's header to sort the table by it, and click an order to
//! see it in the sidebar.
//!
//! The data is made up, and compiled into the app with `include_str!`.
use dappr::prelude::*;

const ORDERS_CSV: &str = include_str!("../orders.csv");
const ALL_REGIONS: &str = "All regions";

/// Loads the orders and adds a `revenue` column computed from two others.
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

    // If the CSV cannot be read, the app stops here and the page shows the
    // error, below the title.
    let orders = load_orders()?;

    // ---- Inputs, in the sidebar --------------------------------------
    let sidebar = dapp.sidebar();
    sidebar.subheader("Filters");

    // The choices come from the data itself.
    let mut regions = vec![ALL_REGIONS.to_string()];
    if let Some(column) = orders.column("region") {
        regions.extend(column.unique().iter().map(|cell| cell.to_string()));
    }
    // `in_address` keeps a choice in the page's address
    // (`?region=North&product=kettle`), so a copied link opens on it.
    let region = sidebar
        .select("Region", &regions)
        .in_address("region")
        .value();
    let search = sidebar
        .text_input("Product contains")
        .placeholder("e.g. coffee")
        .in_address("product")
        .value();
    let min_units = sidebar
        .slider("At least this many units", 1.0, 12.0, 1.0)
        .value();
    let hide_returned = sidebar.checkbox("Hide returned orders", false).value();

    // ---- The table to show, recomputed when any input changes -------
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

    // ---- Headline figures derived from the table being shown ---------
    let [orders_col, units_col, revenue_col] = dapp.columns();
    orders_col.metric("Orders", shown.map(|table| table.n_rows()));
    units_col.metric(
        "Units",
        shown.map(|table| format_compact(table.column("units").map_or(0.0, DColumn::sum))),
    );
    revenue_col.metric(
        "Revenue",
        shown.map(|table| format_compact(table.column("revenue").map_or(0.0, DColumn::sum))),
    );

    // Click a header to sort by its column. Money is written with two
    // decimals; sorting still uses the numbers, and covers every page.
    let table = dapp
        .table(&shown)
        .format("unit_price", Format::Decimals(2))
        .format("revenue", Format::Decimals(2))
        .page_size(8);

    // The order clicked (or picked with the keyboard), in the sidebar.
    // `selected` is its row in `shown`, and goes back to `None` when the
    // filters change.
    let picked = table.selected();
    sidebar.subheader("Order");
    sidebar.text(computed!(picked, shown => {
        match picked.and_then(|index| shown.row(index)) {
            Some(order) => describe(&order),
            None => "Click an order to see it here.".to_string(),
        }
    }));
    Ok(())
}

/// One order in a sentence: "Order 1002, 2026-03-19: 8 × Espresso machine
/// at 249.00, North."
fn describe(order: &Row) -> String {
    let price = order
        .number("unit_price")
        .map(|n| Format::Decimals(2).apply(n));
    let returned = if order.bool("returned") == Some(true) {
        " Returned."
    } else {
        ""
    };
    format!(
        "Order {}, {}: {} \u{d7} {} at {}, {}.{returned}",
        order
            .get("order_id")
            .map(Cell::to_string)
            .unwrap_or_default(),
        order.text("date").unwrap_or_default(),
        order.get("units").map(Cell::to_string).unwrap_or_default(),
        order.text("product").unwrap_or_default(),
        price.unwrap_or_default(),
        order.text("region").unwrap_or_default(),
    )
}
