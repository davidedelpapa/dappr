//! The benchmark's app, in Dappr: the same page as the other frameworks'
//! (see `bench/README.md`). It reads `data/crates-ROWS.csv`, ROWS from the
//! page's `?rows=` (10000 if absent).
use dappr::prelude::*;

#[dappr::main]
fn app(dapp: &Dapp) {
    let rows = dapp.query_param("rows").get();
    let rows = if rows.is_empty() {
        "10000".to_string()
    } else {
        rows
    };
    let crates = fetch_table(format!("data/crates-{rows}.csv"));

    dapp.title("Crates");
    let filter = dapp.text_input("Filter by name").value();

    let matching = computed!(crates, filter => {
        let filter = filter.to_lowercase();
        crates.map(|crates| {
            crates
                .filter(|row| {
                    row.text("crate")
                        .is_some_and(|name| name.to_lowercase().contains(&filter))
                })
                .sort_by("downloads", true)
        })
    });
    let per_category = matching.map(|matching| {
        matching.map(|table| {
            table
                .group_by("category")
                .sum("downloads")
                .sort_by("category", false)
        })
    });

    dapp.load_status(&crates);
    dapp.bar_chart(&per_category, "category", &["downloads"]);
    dapp.table(&matching);
    dapp.text(computed!(crates, matching => match (crates, matching) {
        (Loadable::Ready(all), Loadable::Ready(shown)) => {
            format!("Showing {} of {} crates", shown.n_rows(), all.n_rows())
        }
        _ => String::new(),
    }));
}
