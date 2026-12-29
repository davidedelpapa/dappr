//! A first data app: a table, an input, and what follows from them.
//!
//! Swap `visits.csv` for data of your own, and change the names of the
//! columns below to match.
use dappr::prelude::*;

const VISITS: &str = include_str!("../visits.csv");

#[dappr::main]
fn app(dapp: &Dapp) -> Result<(), DataError> {
    title!("{{project-name | title_case}}");

    // If the data cannot be read, the app stops here and the page says why.
    let visits = DTable::from_csv(VISITS)?;

    let pages = visits.column("page").map_or(vec![], DColumn::unique);
    let page = dapp.select("Page", &pages).value();

    // Computed again whenever another page is picked.
    let shown = computed!(page => visits.filter(|row| row.get("page") == Some(&page)));

    dapp.metric(
        "Visits so far",
        shown.map(|table| format_compact(table.column("visits").map_or(0.0, DColumn::sum))),
    );
    dapp.line_chart(&shown, "month", &["visits"]);
    dapp.table(&shown);
    Ok(())
}
