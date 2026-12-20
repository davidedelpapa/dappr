//! # Charts example
//!
//! `line_chart`, `area_chart`, `bar_chart` and `scatter_chart` each take a
//! table, the column for the x-axis, and the columns to plot; `histogram`
//! takes a table and one column. Give them a `Signal<DTable>` and they
//! redraw when the inputs change.
//!
//! `series_by` splits one column into a series per value of another: a
//! line per region, from a table with a row per order.
//!
//! Every chart comes with a legend (when it has several series), a read-out
//! that follows the pointer or the arrow keys, and a "Show data" table.
//!
//! `log_y` and `log_x` put numbers that span powers of ten on log scales,
//! where each power of ten gets the same room.
//!
//! Dates on the x-axis give a time axis, however they are written, as long
//! as they cannot be misread; the last section reads four different forms.
//!
//! The data is made up. `orders.csv` is the one from the `data` example.
use dappr::prelude::*;

const MONTHLY_CSV: &str = include_str!("../monthly.csv");
const ORDERS_CSV: &str = include_str!("../../data/orders.csv");
const BALANCE_CSV: &str = include_str!("../balance.csv");
const WEATHER_CSV: &str = include_str!("../weather.csv");
const SERVERS_CSV: &str = include_str!("../servers.csv");
const DOWNLOADS_CSV: &str = include_str!("../downloads.csv");
const CRATES_CSV: &str = include_str!("../crates.csv");
const ALL_PRODUCTS: &str = "All products";

#[dappr::main]
fn app(dapp: &Dapp) {
    title!("Charts");

    let [Ok(monthly), Ok(mut orders), Ok(balance), Ok(weather), Ok(servers), Ok(downloads), Ok(crates)] =
        [
            MONTHLY_CSV,
            ORDERS_CSV,
            BALANCE_CSV,
            WEATHER_CSV,
            SERVERS_CSV,
            DOWNLOADS_CSV,
            CRATES_CSV,
        ]
        .map(DTable::from_csv)
    else {
        dapp.text("Could not read the example data.");
        return;
    };
    let revenue: Vec<Option<f64>> = orders
        .rows()
        .map(|row| Some(row.number("units")? * row.number("unit_price")?))
        .collect();
    orders.push_column(DColumn::from_values("revenue", revenue));
    // The month of each order (2026-03), for totals per month.
    let months: Vec<Option<String>> = orders
        .rows()
        .map(|row| Some(row.text("date")?.get(..7)?.to_string()))
        .collect();
    orders.push_column(DColumn::from_values("month", months));

    let all_orders_average = orders
        .column("revenue")
        .and_then(DColumn::mean)
        .unwrap_or(1.0);

    // ---- A fixed line chart -------------------------------------------
    dapp.line_chart(&monthly, "month", &["north", "south", "east"])
        .title("Units sold per month, by region")
        .y_label("Units");

    // The same numbers as parts of a whole: stacked, the bar's height
    // is the total and the segments are the regions.
    dapp.bar_chart(&monthly, "month", &["north", "south", "east"])
        .stacked()
        .title("Units sold per month, all regions")
        .height(280);

    // ---- Charts that follow an input ----------------------------------
    let mut products = vec![ALL_PRODUCTS.to_string()];
    if let Some(column) = orders.column("product") {
        products.extend(column.unique().iter().map(|cell| cell.to_string()));
    }
    let product = dapp.select("Product", &products).value();

    let selected = product.map(move |product| {
        orders
            .filter(|row| product == ALL_PRODUCTS || row.text("product") == Some(product.as_str()))
    });

    // When the point is one number, say it with a figure, not a chart.
    let [orders_col, revenue_col, average_col] = dapp.columns();
    let revenue_total = selected.map(|orders| orders.column("revenue").map_or(0.0, DColumn::sum));
    orders_col.metric("Orders", selected.map(|orders| orders.n_rows()));
    revenue_col.metric("Revenue", revenue_total.map(|total| format_compact(*total)));
    // How this selection's average order compares with all orders.
    let average_all = all_orders_average;
    let average = selected.map(|orders| {
        orders
            .column("revenue")
            .and_then(DColumn::mean)
            .unwrap_or(0.0)
    });
    average_col
        .metric("Average order", average.map(|a| format!("{a:.2}")))
        .delta(
            average.map(move |a| (a / average_all - 1.0) * 100.0),
            "% vs all products",
        );

    // Dates on the x-axis become a time axis: orders are placed by
    // when they happened, however unevenly they are spread.
    let per_day = selected.map(|orders| {
        orders
            .group_by("date")
            .sum("revenue")
            .sort_by("date", false)
    });
    dapp.area_chart(per_day, "date", &["revenue"])
        .title("Revenue per day")
        .height(260);

    // A row per order: `series_by` draws a line per region, adding up
    // each region's orders per month. West sold nothing in February or
    // May, and its line passes over those months. Series take colours in
    // the order they first appear, so sorting by region keeps each
    // region's colour whatever the product.
    let by_month = selected.map(|orders| orders.sort_by("region", false));
    dapp.line_chart(by_month, "month", &["revenue"])
        .series_by("region")
        .title("Revenue per month, by region")
        .height(260);

    let [left, right] = dapp.columns();

    // Bars compare totals, so first add up the orders of each region.
    // Groups come in the order they first appear, which changes with
    // the filter; sorting by name keeps each region's bar in its place.
    let by_region = selected.map(|orders| {
        orders
            .group_by("region")
            .sum("revenue")
            .sort_by("region", false)
    });
    left.bar_chart(by_region, "region", &["revenue"])
        .title("Revenue by region")
        .height(280);

    // One dot per order.
    right
        .scatter_chart(&selected, "units", &["revenue"])
        .title("Order size and revenue")
        .x_label("Units in the order")
        .height(280);

    // Long category names read best on sideways bars, largest first.
    let by_product = selected.map(|orders| {
        orders
            .group_by("product")
            .sum("revenue")
            .sort_by("revenue", true)
    });
    dapp.bar_chart(by_product, "product", &["revenue"])
        .horizontal()
        .title("Revenue by product")
        .height(240);

    // How are order values spread? Most are small, a few are large.
    dapp.histogram(&selected, "revenue")
        .title("Orders by revenue")
        .x_label("Revenue of the order")
        .y_label("Orders")
        .height(260);

    // ---- Log scales ----------------------------------------------------
    header!("Numbers that span powers of ten");
    dapp.text(
        "On a log scale each power of ten gets the same room, so a crate \
         with 48 downloads and one with 312 million fit on one chart. \
         The crates are made up.",
    );

    let [left, right] = dapp.columns();
    // On a plain scale every bar after the third would be a sliver.
    left.bar_chart(&crates, "crate", &["downloads"])
        .horizontal()
        .log_y()
        .title("Downloads per crate")
        .height(320);
    // Both axes on log scales: crates with more versions have many more
    // downloads, close to a straight line.
    right
        .scatter_chart(&crates, "versions", &["downloads"])
        .log_x()
        .log_y()
        .title("Versions and downloads")
        .x_label("Versions published")
        .height(320);

    // ---- Dates as they come -------------------------------------------
    header!("Dates as they come");
    dapp.text(
        "Dates are placed by time however they are written, as long as \
         they cannot be misread. Each chart here reads a different form.",
    );

    let [left, right] = dapp.columns();
    // A bank statement names the month: 5 Mar 2026.
    left.line_chart(&balance, "date", &["balance"])
        .title("Account balance")
        .height(240);
    // Much of Europe puts the day first, with dots: 05.03.2026.
    right
        .line_chart(&weather, "date", &["low", "high"])
        .title("Daily low and high, °C")
        .height(240);

    let [left, right] = dapp.columns();
    // Two servers, each logging in its own time zone (+01:00 and
    // -05:00). The offsets are applied, so both land on one clock, and
    // each is slowest in its own afternoon, six hours apart. With
    // offsets that differ the axis would be in UTC; here it is on
    // Rome's clock. The read-out shows each time as logged.
    left.scatter_chart(&servers, "time", &["Rome", "New York"])
        .time_offset("+01:00")
        .title("Response times of two servers")
        .x_label("Time in Rome")
        .y_label("ms")
        .height(240);
    // 03/09/2026 is the 9th of March in the US and the 3rd of September
    // in much of the world, so it is only read when you say which.
    right
        .area_chart(&downloads, "week", &["downloads"])
        .date_format("%m/%d/%Y")
        .title("Downloads per week")
        .height(240);
}
