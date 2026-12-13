use dappr::prelude::*;

#[dappr::main]
fn app(dapp: &Dapp) {
    let monthly = dapp.slider("Saved per month", 50.0, 1000.0, 300.0).value();
    let rate = dapp.slider("Yearly return (%)", 0.0, 10.0, 5.0).value();

    let savings = computed!(monthly, rate => {
        let mut table = DTable::with_columns(&["year", "saved", "worth"]);
        let mut worth = 0.0;
        for year in 0..=30 {
            table.push_row((year, monthly * 12.0 * year as f64, worth));
            worth = (worth + monthly * 12.0) * (1.0 + rate / 100.0);
        }
        table
    });

    dapp.area_chart(&savings, "year", &["saved", "worth"])
        .title("Your savings over 30 years");
}
