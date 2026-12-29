// The test data is written as CSV text, so these tests need the `csv` feature.
#![cfg(feature = "csv")]
#![allow(dead_code)]
use dappr::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use wasm_bindgen_test::*;
use web_sys::{Element, HtmlElement, KeyboardEvent, KeyboardEventInit, MouseEvent, MouseEventInit};

wasm_bindgen_test_configure!(run_in_browser);

async fn sleep(ms: i32) {
    let promise = js_sys::Promise::new(&mut |resolve, _| {
        web_sys::window()
            .unwrap()
            .set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, ms)
            .unwrap();
    });
    JsFuture::from(promise).await.unwrap();
}

fn sales() -> DTable {
    DTable::from_csv("month,north,south\nJan,120,80\nFeb,150,95\nMar,90,140\nApr,200,130").unwrap()
}

fn one(root: &Element, selector: &str) -> HtmlElement {
    root.query_selector(selector)
        .unwrap()
        .unwrap_or_else(|| panic!("nothing matches {selector}"))
        .unchecked_into()
}

fn count(root: &Element, selector: &str) -> u32 {
    root.query_selector_all(selector).unwrap().length()
}

fn texts(root: &Element, selector: &str) -> Vec<String> {
    let nodes = root.query_selector_all(selector).unwrap();
    (0..nodes.length())
        .map(|i| nodes.item(i).unwrap().text_content().unwrap())
        .collect()
}

/// Moves the pointer to a spot given as fractions of the plot's size.
fn pointer_to(chart: &Chart, fx: f64, fy: f64) {
    let plot = one(chart.element(), ".dappr-chart-plot");
    let bounds = one(chart.element(), ".dappr-chart-drawing").get_bounding_client_rect();
    let init = MouseEventInit::new();
    init.set_client_x((bounds.left() + bounds.width() * fx) as i32);
    init.set_client_y((bounds.top() + bounds.height() * fy) as i32);
    let event = MouseEvent::new_with_mouse_event_init_dict("pointermove", &init).unwrap();
    plot.dispatch_event(&event).unwrap();
}

fn press(chart: &Chart, key: &str) {
    let init = KeyboardEventInit::new();
    init.set_key(key);
    let event = KeyboardEvent::new_with_keyboard_event_init_dict("keydown", &init).unwrap();
    one(chart.element(), ".dappr-chart-plot")
        .dispatch_event(&event)
        .unwrap();
}

fn tooltip(chart: &Chart) -> Option<Vec<String>> {
    let tip = one(chart.element(), ".dappr-chart-tooltip");
    (!tip.hidden()).then(|| {
        let mut lines = texts(&tip, ".dappr-chart-tooltip-title");
        let rows = tip.query_selector_all(".dappr-chart-tooltip-row").unwrap();
        for i in 0..rows.length() {
            let row: Element = rows.item(i).unwrap().unchecked_into();
            lines.push(format!(
                "{} {}",
                one(&row, "strong").text_content().unwrap(),
                one(&row, ".dappr-chart-tooltip-name")
                    .text_content()
                    .unwrap()
            ));
        }
        lines
    })
}

/// The class of the colour key on the read-out's first row.
fn readout_key(chart: &Chart) -> String {
    let tip = one(chart.element(), ".dappr-chart-tooltip");
    one(&one(&tip, ".dappr-chart-tooltip-row"), "span").class_name()
}

#[wasm_bindgen_test]
async fn test_line_chart_has_title_legend_marks_and_fits_its_place() {
    let dapp = Dapp::new();
    let chart = dapp
        .line_chart(sales(), "month", &["north", "south"])
        .title("Monthly sales")
        .y_label("Units");
    let el = chart.element();
    sleep(60).await; // let the chart learn its width

    assert_eq!(el.tag_name(), "FIGURE");
    assert_eq!(texts(el, "figcaption"), vec!["Monthly sales"]);
    assert_eq!(
        texts(el, ".dappr-chart-legend-item"),
        vec!["north", "south"]
    );
    assert_eq!(count(el, "svg .dappr-chart-line"), 2);
    assert!(texts(el, "svg text").contains(&"Units".to_string()));
    assert!(texts(el, "svg text").contains(&"Jan".to_string()));

    // Drawn at the width of its place on the page, not a fixed size.
    let svg = one(el, "svg");
    let drawn: f64 = svg.get_attribute("width").unwrap().parse().unwrap();
    assert_eq!(drawn, f64::from(el.client_width()));
    assert!(drawn > 100.0);

    // The first two series take the first two palette colours, in order.
    let colour = |selector: &str| {
        web_sys::window()
            .unwrap()
            .get_computed_style(&one(el, selector))
            .unwrap()
            .unwrap()
            .get_property_value("stroke")
            .unwrap()
    };
    assert_eq!(
        colour("svg .dappr-chart-line.dappr-s0"),
        "rgb(42, 120, 214)"
    );
    assert_eq!(
        colour("svg .dappr-chart-line.dappr-s1"),
        "rgb(235, 104, 52)"
    );
}

#[wasm_bindgen_test]
fn test_single_series_needs_no_legend() {
    let dapp = Dapp::new();
    let chart = dapp.bar_chart(sales(), "month", "north");
    let el = chart.element();
    assert!(one(el, ".dappr-chart-legend").hidden());
    assert!(one(el, "figcaption").hidden());
    assert_eq!(count(el, "svg .dappr-chart-bars path"), 4);
}

#[wasm_bindgen_test]
async fn test_readout_follows_the_pointer_and_shows_every_series() {
    let dapp = Dapp::new();
    let chart = dapp.line_chart(sales(), "month", &["north", "south"]);
    sleep(60).await;
    assert!(tooltip(&chart).is_none());

    // Far left: the first month. The pointer is nowhere near a line
    // vertically, and does not need to be.
    pointer_to(&chart, 0.12, 0.05);
    assert_eq!(
        tooltip(&chart).unwrap(),
        vec!["Jan", "120 north", "80 south"]
    );
    let el = chart.element();
    assert_eq!(
        one(el, ".dappr-chart-crosshair")
            .get_attribute("visibility")
            .unwrap(),
        "visible"
    );

    pointer_to(&chart, 0.9, 0.9);
    assert_eq!(
        tooltip(&chart).unwrap(),
        vec!["Apr", "200 north", "130 south"]
    );

    one(el, ".dappr-chart-plot")
        .dispatch_event(&MouseEvent::new("pointerleave").unwrap())
        .unwrap();
    assert!(tooltip(&chart).is_none());
    assert_eq!(
        one(el, ".dappr-chart-crosshair")
            .get_attribute("visibility")
            .unwrap(),
        "hidden"
    );
}

#[wasm_bindgen_test]
async fn test_readout_works_from_the_keyboard() {
    let dapp = Dapp::new();
    let chart = dapp.bar_chart(sales(), "month", "north");
    sleep(60).await;
    let plot = one(chart.element(), ".dappr-chart-plot");
    assert_eq!(plot.tab_index(), 0);

    plot.focus().unwrap();
    assert_eq!(tooltip(&chart).unwrap(), vec!["Jan", "120 north"]);
    assert!(readout_key(&chart).contains("dappr-chart-swatch-bar"));
    press(&chart, "ArrowRight");
    assert_eq!(tooltip(&chart).unwrap(), vec!["Feb", "150 north"]);
    press(&chart, "End");
    assert_eq!(tooltip(&chart).unwrap(), vec!["Apr", "200 north"]);
    press(&chart, "ArrowRight"); // already at the end
    assert_eq!(tooltip(&chart).unwrap(), vec!["Apr", "200 north"]);
    press(&chart, "Home");
    assert_eq!(tooltip(&chart).unwrap(), vec!["Jan", "120 north"]);
    press(&chart, "Escape");
    assert!(tooltip(&chart).is_none());
}

#[wasm_bindgen_test]
async fn test_scatter_readout_needs_the_pointer_near_a_dot() {
    let dapp = Dapp::new();
    let data = DTable::from_csv("minutes,km\n10,2\n20,5\n30,9").unwrap();
    let chart = dapp.scatter_chart(&data, "minutes", "km");
    sleep(60).await;
    let el = chart.element();
    assert_eq!(count(el, "svg .dappr-chart-dots circle"), 3);

    // Right on the middle dot.
    let drawing = one(el, ".dappr-chart-drawing").get_bounding_client_rect();
    let dot = el
        .query_selector_all("svg .dappr-chart-dots circle")
        .unwrap()
        .item(1)
        .unwrap()
        .unchecked_into::<Element>()
        .get_bounding_client_rect();
    let fx = (dot.left() + dot.width() / 2.0 - drawing.left() + 5.0) / drawing.width();
    let fy = (dot.top() + dot.height() / 2.0 - drawing.top() + 5.0) / drawing.height();
    pointer_to(&chart, fx, fy);
    assert_eq!(tooltip(&chart).unwrap(), vec!["minutes: 20", "5 km"]);
    // Its key is a dot, like the mark it describes.
    assert!(readout_key(&chart).contains("dappr-chart-swatch-dot"));

    // In empty space, away from every dot: nothing.
    pointer_to(&chart, 0.5, 0.05);
    assert!(tooltip(&chart).is_none());
}

/// Names and values from the data are shown as text, wherever they land.
#[wasm_bindgen_test]
async fn test_text_from_data_never_becomes_markup() {
    let dapp = Dapp::new();
    let mut data = DTable::with_columns(&["<b>when</b>", "<img src=x onerror=alert(1)>", "b"]);
    data.push_row(("<i>one</i>", 1, 2));
    data.push_row(("<i>two</i>", 3, 4));
    let chart = dapp.line_chart(&data, "<b>when</b>", &["<img src=x onerror=alert(1)>", "b"]);
    sleep(60).await;
    pointer_to(&chart, 0.1, 0.5);
    let el = chart.element();

    assert_eq!(count(el, "img, b, i"), 0);
    assert_eq!(tooltip(&chart).unwrap()[0], "<i>one</i>");
    assert_eq!(
        texts(el, ".dappr-chart-legend-item")[0],
        "<img src=x onerror=alert(1)>"
    );
}

#[wasm_bindgen_test]
async fn test_chart_and_its_table_follow_the_data() {
    let dapp = Dapp::new();
    let big_only = dapp.checkbox("Only months above 100", false);
    let data = sales();
    let shown = big_only
        .value()
        .map(move |big| data.filter(|row| !big || row.number("north") > Some(100.0)));
    let chart = dapp.bar_chart(&shown, "month", "north");
    let el = chart.element();
    sleep(60).await;

    // The table view holds exactly the plotted columns.
    assert_eq!(texts(el, "details thead th"), vec!["month", "north"]);
    assert_eq!(count(el, "details tbody tr"), 4);
    assert_eq!(count(el, "svg .dappr-chart-bars path"), 4);

    big_only.set(true);
    assert_eq!(count(el, "svg .dappr-chart-bars path"), 3);
    assert_eq!(
        texts(el, "details tbody td:first-child"),
        vec!["Jan", "Feb", "Apr"]
    );

    // Nothing left to draw: say so instead of an empty frame.
    chart.data().set(DTable::with_columns(&["month", "north"]));
    assert_eq!(texts(el, "svg text"), vec!["No data to plot"]);
}

#[wasm_bindgen_test]
fn test_too_many_series_is_reported() {
    let dapp = Dapp::new();
    let data = DTable::from_csv("x,a,b,c,d\n1,1,2,3,4\n2,2,3,4,5").unwrap();
    let chart = dapp.scatter_chart(&data, "x", &["a", "b", "c", "d"]);
    let el = chart.element();
    assert_eq!(texts(el, ".dappr-chart-legend-item"), vec!["a", "b", "c"]);
    let note = one(el, ".dappr-chart-note");
    assert!(!note.hidden());
    assert!(
        note.text_content()
            .unwrap()
            .starts_with("Showing the first 3 of 4 series")
    );
}

#[wasm_bindgen_test]
async fn test_series_by_follows_the_crates_picked() {
    let dapp = Dapp::new();
    // A row per crate per day, as a nightly job would write it.
    let downloads = DTable::from_csv(
        "date,crate,downloads\n\
         2026-03-01,serde,410\n2026-03-01,tokio,250\n2026-03-01,rand,90\n\
         2026-03-02,serde,430\n2026-03-02,tokio,270\n2026-03-02,rand,95",
    )
    .unwrap();
    let picked = dapp.text_input("Compare").with_value("serde,tokio");
    let shown = picked.value().map(move |picked| {
        let names: Vec<&str> = picked.split(',').map(str::trim).collect();
        downloads.filter(|row| row.text("crate").is_some_and(|name| names.contains(&name)))
    });
    let chart = dapp
        .line_chart(&shown, "date", "downloads")
        .series_by("crate");
    let el = chart.element();
    sleep(60).await;

    // One line per crate picked, named in the legend; the table view has a
    // column per crate.
    assert_eq!(count(el, "svg .dappr-chart-line"), 2);
    assert_eq!(
        texts(el, ".dappr-chart-legend-item"),
        vec!["serde", "tokio"]
    );
    assert_eq!(
        texts(el, "details thead th"),
        vec!["date", "serde", "tokio"]
    );
    assert_eq!(
        texts(el, "details tbody tr:first-child td"),
        vec!["2026-03-01", "410", "250"]
    );

    picked.set("serde, tokio, rand".to_string());
    assert_eq!(count(el, "svg .dappr-chart-line"), 3);
    assert_eq!(
        texts(el, ".dappr-chart-legend-item"),
        vec!["serde", "tokio", "rand"]
    );

    // One crate: one line, and no legend.
    picked.set("rand".to_string());
    assert_eq!(count(el, "svg .dappr-chart-line"), 1);
    assert!(one(el, ".dappr-chart-legend").hidden());
}

// ---- More kinds of chart -----------------------------------------------------

#[wasm_bindgen_test]
async fn test_log_scales_space_by_ratio_and_say_what_they_leave_out() {
    let dapp = Dapp::new();
    let data =
        DTable::from_csv("crate,downloads\nserde,250000000\ntokio,180000000\nfew,4000\nnew,12")
            .unwrap();
    let source = Signal::new(data.clone());
    let chart = dapp.bar_chart(&source, "crate", "downloads").log_y();
    sleep(60).await;
    let el = chart.element();

    // Ticks at powers of ten, so a crate with 12 downloads still shows.
    let ticks = texts(el, "svg .dappr-chart-ticks text");
    assert!(ticks.starts_with(&["10".to_string()]), "{ticks:?}");
    assert!(ticks.contains(&"1B".to_string()), "{ticks:?}");
    assert_eq!(count(el, "svg .dappr-chart-bars path"), 4);
    assert!(one(el, ".dappr-chart-note").hidden());
    // The read-out and the table keep the real numbers.
    pointer_to(&chart, 0.9, 0.5);
    assert_eq!(tooltip(&chart).unwrap(), vec!["new", "12 downloads"]);

    // A crate with no downloads cannot sit on a log scale: it is left out,
    // and the note says so.
    let mut with_zero = data.clone();
    with_zero.push_row(("empty", 0));
    source.set(with_zero);
    assert_eq!(count(el, "svg .dappr-chart-bars path"), 4);
    let note = one(el, ".dappr-chart-note");
    assert!(!note.hidden());
    assert_eq!(
        note.text_content().unwrap(),
        "Left out 1 value at or below zero: a log scale cannot show it"
    );
    assert_eq!(count(el, "details tbody tr"), 5);

    // A histogram on a log x: ranges even on the scale, written plainly.
    let spread = DTable::from_csv("downloads\n3\n40\n55\n700\n8000\n9500\n120000").unwrap();
    let histogram = dapp.histogram(&spread, "downloads").log_x();
    sleep(60).await;
    let el = histogram.element();
    let counts: f64 = texts(el, "details tbody td:last-child")
        .iter()
        .map(|t| t.parse::<f64>().unwrap())
        .sum();
    assert_eq!(counts, 7.0);
    let from = texts(el, "details tbody td:first-child");
    assert!(from.iter().all(|f| f.len() <= 7), "{from:?}");
}

#[wasm_bindgen_test]
async fn test_area_chart_has_a_fill_and_a_line_readout() {
    let dapp = Dapp::new();
    let chart = dapp.area_chart(sales(), "month", "north");
    sleep(60).await;
    let el = chart.element();
    assert_eq!(count(el, "svg .dappr-chart-area"), 1);
    assert_eq!(count(el, "svg .dappr-chart-line"), 1);
    // The fill is a light wash of the series colour.
    let style = web_sys::window()
        .unwrap()
        .get_computed_style(&one(el, "svg .dappr-chart-area"))
        .unwrap()
        .unwrap();
    assert_eq!(
        style.get_property_value("fill").unwrap(),
        "rgb(42, 120, 214)"
    );
    assert!(
        style
            .get_property_value("opacity")
            .unwrap()
            .parse::<f64>()
            .unwrap()
            < 0.2
    );

    pointer_to(&chart, 0.9, 0.5);
    assert_eq!(tooltip(&chart).unwrap(), vec!["Apr", "200 north"]);
    assert_eq!(
        one(el, ".dappr-chart-crosshair")
            .get_attribute("visibility")
            .unwrap(),
        "visible"
    );
}

#[wasm_bindgen_test]
async fn test_dates_get_a_time_axis() {
    let dapp = Dapp::new();
    let data = DTable::from_csv("day,v\n2026-01-01,1\n2026-01-02,2\n2026-01-11,3").unwrap();
    let chart = dapp.line_chart(&data, "day", "v");
    sleep(60).await;
    let el = chart.element();
    // Ticks are round dates, not the three rows' own labels.
    let ticks = texts(el, "svg .dappr-chart-ticks text");
    assert!(ticks.iter().any(|t| t.starts_with("Jan ")), "{ticks:?}");
    assert!(!ticks.contains(&"2026-01-11".to_string()));
    // The read-out still shows the date as written.
    pointer_to(&chart, 0.95, 0.5);
    assert_eq!(tooltip(&chart).unwrap(), vec!["2026-01-11", "3 v"]);
}

#[wasm_bindgen_test]
async fn test_stacked_bars_stack_and_list_every_series() {
    let dapp = Dapp::new();
    let grouped = dapp.bar_chart(sales(), "month", &["north", "south"]);
    let stacked = dapp
        .bar_chart(sales(), "month", &["north", "south"])
        .stacked();
    sleep(60).await;

    let first_two = |chart: &Chart| {
        let bars = chart
            .element()
            .query_selector_all("svg .dappr-chart-bars path")
            .unwrap();
        // The first bar of each series: both belong to January.
        let rect = |i: u32| {
            bars.item(i)
                .unwrap()
                .unchecked_into::<Element>()
                .get_bounding_client_rect()
        };
        (rect(0), rect(4))
    };
    let (north, south) = first_two(&grouped);
    assert!(
        south.left() > north.right(),
        "grouped bars sit side by side"
    );
    let (north, south) = first_two(&stacked);
    assert!(
        (south.left() - north.left()).abs() < 0.5,
        "stacked bars share a column"
    );
    assert!(
        south.bottom() <= north.top(),
        "the second series sits on the first"
    );

    assert_eq!(
        texts(stacked.element(), ".dappr-chart-legend-item"),
        vec!["north", "south"]
    );
    pointer_to(&stacked, 0.2, 0.5);
    assert_eq!(
        tooltip(&stacked).unwrap(),
        vec!["Jan", "120 north", "80 south"]
    );
}

#[wasm_bindgen_test]
async fn test_histogram_counts_and_follows_the_data() {
    let dapp = Dapp::new();
    let data = DTable::from_csv("minutes\n1\n2\n2\n3\n11\n12\n13\n14\n15\n28\n30").unwrap();
    let source = Signal::new(data.clone());
    let chart = dapp.histogram(&source, "minutes").bins(3);
    sleep(60).await;
    let el = chart.element();

    assert_eq!(count(el, "svg .dappr-chart-bars path"), 3);
    assert!(one(el, ".dappr-chart-legend").hidden());
    // The table view lists the ranges and their counts.
    assert_eq!(texts(el, "details thead th"), vec!["from", "to", "rows"]);
    assert_eq!(
        texts(el, "details tbody td"),
        vec!["0", "10", "4", "10", "20", "5", "20", "30", "2"]
    );
    pointer_to(&chart, 0.5, 0.5);
    assert_eq!(tooltip(&chart).unwrap(), vec!["10 \u{2013} 20", "5 rows"]);

    // Fewer rows: the bars and the table follow.
    source.set(data.filter(|row| row.number("minutes") < Some(10.0)));
    assert_eq!(
        texts(el, "details tbody td:last-child")
            .iter()
            .map(|t| t.parse::<f64>().unwrap())
            .sum::<f64>(),
        4.0
    );

    // Asking for more bars redraws with more.
    let finer = dapp.histogram(&data, "minutes").bins(6);
    assert!(count(finer.element(), "details tbody tr") > 3);

    // With a y label, the counts take its name, in the read-out and the
    // table alike.
    let labelled = dapp.histogram(&data, "minutes").bins(3).y_label("Trips");
    sleep(60).await;
    let el = labelled.element();
    assert_eq!(texts(el, "details thead th"), vec!["from", "to", "Trips"]);
    pointer_to(&labelled, 0.5, 0.5);
    assert_eq!(
        tooltip(&labelled).unwrap(),
        vec!["10 \u{2013} 20", "5 Trips"]
    );
}

#[wasm_bindgen_test]
async fn test_horizontal_bars_lie_on_their_side_and_read_out_by_row() {
    let dapp = Dapp::new();
    let data = DTable::from_csv(
        "product,revenue\nEspresso machine,5200\nCoffee grinder,1800\nA very long product name indeed,900",
    )
    .unwrap();
    let chart = dapp.bar_chart(&data, "product", "revenue").horizontal();
    sleep(60).await;
    let el = chart.element();

    let bars = el.query_selector_all("svg .dappr-chart-bars path").unwrap();
    let rect = |i: u32| {
        bars.item(i)
            .unwrap()
            .unchecked_into::<Element>()
            .get_bounding_client_rect()
    };
    let (first, second) = (rect(0), rect(1));
    // Wider than tall, one under the other, starting at the same x.
    assert!(first.width() > first.height() * 3.0);
    assert!(second.top() > first.bottom());
    assert!((first.left() - second.left()).abs() < 0.5);
    // The larger value is the longer bar.
    assert!(first.width() > second.width() * 2.0);

    // Pointing anywhere in a row reads that row, long name in full.
    pointer_to(&chart, 0.9, 0.8);
    assert_eq!(
        tooltip(&chart).unwrap(),
        vec!["A very long product name indeed", "900 revenue"]
    );
    pointer_to(&chart, 0.5, 0.15);
    assert_eq!(
        tooltip(&chart).unwrap(),
        vec!["Espresso machine", "5,200 revenue"]
    );
    // The highlight is a row, not a column.
    let band = one(el, ".dappr-chart-band").get_bounding_client_rect();
    assert!(band.width() > band.height() * 2.0);
}

#[wasm_bindgen_test]
async fn test_date_format_gives_ambiguous_dates_a_time_axis() {
    let dapp = Dapp::new();
    let data = DTable::from_csv("day,v\n01/02/2026,1\n02/02/2026,2\n11/02/2026,3").unwrap();
    let plain = dapp.line_chart(&data, "day", "v");
    let dated = dapp.line_chart(&data, "day", "v").date_format("%d/%m/%Y");
    sleep(60).await;
    let has_month_ticks = |chart: &Chart| {
        texts(chart.element(), "svg .dappr-chart-ticks text")
            .iter()
            .any(|t| t.starts_with("Feb "))
    };
    assert!(!has_month_ticks(&plain));
    assert!(has_month_ticks(&dated));
}

// ---- Metric -------------------------------------------------------------------

#[wasm_bindgen_test]
fn test_metric_shows_label_value_and_follows_a_signal() {
    let dapp = Dapp::new();
    let total = Signal::new(1284.0);
    let metric = dapp.metric("Orders", total.map(|t| format_compact(*t)));
    let el = metric.element();
    assert_eq!(texts(el, ".dappr-metric-label"), vec!["Orders"]);
    assert_eq!(texts(el, ".dappr-metric-value"), vec!["1,284"]);
    assert!(one(el, ".dappr-metric-delta").hidden());

    total.set(12_900.0);
    assert_eq!(texts(el, ".dappr-metric-value"), vec!["12.9K"]);

    // A number signal works as the value too, written as Rust writes it.
    let plain = dapp.metric("Raw", total.clone());
    assert_eq!(texts(plain.element(), ".dappr-metric-value"), vec!["12900"]);
    let count: Signal<usize> = Signal::new(3);
    let rows = dapp.metric("Rows", &count).delta(&count, " new");
    count.set(4);
    assert_eq!(texts(rows.element(), ".dappr-metric-value"), vec!["4"]);
    assert_eq!(
        texts(rows.element(), ".dappr-metric-delta"),
        vec!["\u{25B2} +4 new"]
    );
}

#[wasm_bindgen_test]
fn test_metric_delta_shows_direction_without_relying_on_colour() {
    let dapp = Dapp::new();
    let change = Signal::new(12.5);
    let revenue = dapp
        .metric("Revenue", "48.3K")
        .delta(&change, "% vs last month");
    let delta = one(revenue.element(), ".dappr-metric-delta");
    assert!(!delta.hidden());
    assert_eq!(
        delta.text_content().unwrap(),
        "\u{25B2} +12.5% vs last month"
    );
    assert!(delta.class_name().contains("dappr-metric-good"));

    change.set(-3.0);
    assert_eq!(delta.text_content().unwrap(), "\u{25BC} -3% vs last month");
    assert!(delta.class_name().contains("dappr-metric-bad"));

    change.set(0.0);
    assert_eq!(delta.text_content().unwrap(), "\u{2013} 0% vs last month");
    assert!(delta.class_name().contains("dappr-metric-flat"));

    // For costs, a fall is the good news -- whichever order the calls come in.
    let before = dapp
        .metric("Cost", "9")
        .lower_is_better()
        .delta(-4.0, " this week");
    let after = dapp
        .metric("Cost", "9")
        .delta(-4.0, " this week")
        .lower_is_better();
    for metric in [&before, &after] {
        let delta = one(metric.element(), ".dappr-metric-delta");
        assert_eq!(delta.text_content().unwrap(), "\u{25BC} -4 this week");
        assert!(delta.class_name().contains("dappr-metric-good"));
    }
    let rising_cost = dapp.metric("Cost", "9").delta(4.0, "").lower_is_better();
    assert!(
        one(rising_cost.element(), ".dappr-metric-delta")
            .class_name()
            .contains("dappr-metric-bad")
    );
}

// ---- Bring your own drawing -------------------------------------------------

#[wasm_bindgen_test]
fn test_svg_shows_markup_and_follows_a_signal() {
    let dapp = Dapp::new();
    let radius = Signal::new(5);
    let drawing = dapp.svg(radius.map(|r| {
        format!(r#"<svg viewBox="0 0 40 40" width="80"><circle cx="20" cy="20" r="{r}"/></svg>"#)
    }));
    let el = drawing.element();
    assert_eq!(one(el, "circle").get_attribute("r").unwrap(), "5");
    radius.set(12);
    assert_eq!(one(el, "circle").get_attribute("r").unwrap(), "12");
    assert_eq!(count(el, "svg"), 1);

    let fixed = dapp.svg(r#"<svg width="10" height="10"><rect width="10" height="10"/></svg>"#);
    assert_eq!(count(fixed.element(), "rect"), 1);
}

#[wasm_bindgen_test]
fn test_canvas_draws_and_redraws() {
    let dapp = Dapp::new();
    let first = dapp.canvas(40, 20);
    let second = dapp.canvas(40, 20);
    assert_eq!((first.canvas().width(), first.canvas().height()), (40, 20));
    assert_ne!(first.id(), second.id());

    let pixel = |canvas: &Canvas, x: f64| -> Vec<u8> {
        canvas
            .context_2d()
            .get_image_data(x, 5.0, 1.0, 1.0)
            .unwrap()
            .data()
            .to_vec()
    };
    // Nothing drawn yet: transparent.
    assert_eq!(pixel(&first, 5.0), vec![0, 0, 0, 0]);

    let width = Signal::new(10.0);
    first.draw_on(&width, |canvas, width| {
        let context = canvas.context_2d();
        context.set_fill_style_str("rgb(255, 0, 0)");
        context.fill_rect(0.0, 0.0, *width, 20.0);
    });
    assert_eq!(pixel(&first, 5.0), vec![255, 0, 0, 255]);
    assert_eq!(pixel(&first, 30.0), vec![0, 0, 0, 0]);

    // Wider, then narrower: the canvas is erased between draws.
    width.set(35.0);
    assert_eq!(pixel(&first, 30.0), vec![255, 0, 0, 255]);
    width.set(10.0);
    assert_eq!(pixel(&first, 30.0), vec![0, 0, 0, 0]);
}

/// A chart in a tab that is not shown has no width to draw at: it fits its
/// panel once its tab is shown.
#[wasm_bindgen_test]
async fn test_a_chart_in_a_hidden_tab_fits_once_shown() {
    let dapp = Dapp::new();
    let [_table, chart_tab] = dapp.tabs(["Table", "Chart"]);
    let chart = chart_tab.line_chart(sales(), "month", &["north", "south"]);
    let el = chart.element();
    sleep(60).await;
    assert_eq!(el.client_width(), 0);

    chart_tab.select();
    sleep(60).await;
    let drawn: f64 = one(el, "svg")
        .get_attribute("width")
        .unwrap()
        .parse()
        .unwrap();
    assert_eq!(drawn, f64::from(el.client_width()));
    assert!(drawn > 100.0);
    assert_eq!(count(el, "svg .dappr-chart-line"), 2);
}

/// A chart's format is used wherever its values are written: on their axis,
/// in the read-out and in the table. What is on x stays as it is.
#[wasm_bindgen_test]
async fn test_a_format_writes_the_values_everywhere() {
    let dapp = Dapp::new();
    let growth =
        DTable::from_csv("year,growth,share\n2024,0.048,0.1\n2025,0.1,0.2\n2026,0.152,0.3")
            .unwrap();
    let chart = dapp
        .line_chart(&growth, "year", &["growth", "share"])
        .format(Format::Percent(1));
    sleep(60).await;
    let el = chart.element();
    let first_row = |el: &Element| texts(el, "details tbody tr:first-child td");
    assert_eq!(first_row(el), vec!["2024", "4.8%", "10.0%"]);
    press(&chart, "Home");
    assert_eq!(
        tooltip(&chart).unwrap(),
        vec!["2024", "4.8% growth", "10.0% share"]
    );
    // The value axis comes first, with the decimals its round ticks need.
    let ticks = texts(el, "svg text");
    assert_eq!(ticks[..4], ["0%", "10%", "20%", "30%"]);
    assert!(!ticks[4].contains('%'), "{ticks:?}");

    // Sideways bars, split by a column: the series are made from the data.
    let long = DTable::from_csv("crate,year,price\nserde,2025,40\ntokio,2025,55").unwrap();
    let euros = || Format::with(|n| format!("€{n:.2}"));
    let bars = dapp
        .bar_chart(&long, "year", "price")
        .series_by("crate")
        .horizontal()
        .format(euros());
    sleep(60).await;
    let el = bars.element();
    assert_eq!(first_row(el), vec!["2025", "€40.00", "€55.00"]);
    assert!(texts(el, "svg text").contains(&"€0.00".to_string()));

    // A histogram's values are its counts, not the ranges.
    let counts = dapp.histogram(&long, "price").bins(1).format(euros());
    let row = first_row(counts.element());
    assert_eq!(row.last().unwrap(), "€2.00");
    assert!(!row[0].contains('€'), "{row:?}");
}

/// Without "Show data" the chart ends at the drawing, and the table is up to
/// date again when it comes back.
#[wasm_bindgen_test]
async fn test_show_data_can_be_turned_off() {
    let dapp = Dapp::new();
    let source = Signal::new(sales());
    let chart = dapp.line_chart(&source, "month", "north");
    let el = chart.element().clone();
    let details = one(&el, "details");
    assert!(details.offset_height() > 0);

    let chart = chart.show_data(false);
    assert_eq!(details.offset_height(), 0);
    source.set(sales().head(2));
    sleep(60).await;
    assert_eq!(count(&el, "svg .dappr-chart-hover"), 1);

    let _chart = chart.show_data(true);
    assert!(details.offset_height() > 0);
    assert_eq!(count(&el, "details tbody tr"), 2);
}

/// The colour of each entry in the legend, by its name.
fn legend_colours(el: &Element) -> Vec<(String, String)> {
    let items = el.query_selector_all(".dappr-chart-legend-item").unwrap();
    (0..items.length())
        .map(|i| {
            let item: Element = items.item(i).unwrap().unchecked_into();
            let class = item.first_element_child().unwrap().class_name();
            let colour = class.split(' ').next_back().unwrap().to_string();
            (item.text_content().unwrap(), colour)
        })
        .collect()
}

#[wasm_bindgen_test]
async fn test_a_series_keeps_its_colour_as_others_come_and_go() {
    let dapp = Dapp::new();
    let downloads = DTable::from_csv(
        "date,crate,downloads\n\
         2026-03-01,serde,410\n2026-03-01,tokio,250\n2026-03-01,rand,90\n\
         2026-03-02,serde,430\n2026-03-02,tokio,270\n2026-03-02,rand,95",
    )
    .unwrap();
    let picked = Signal::new(vec!["serde", "tokio", "rand"]);
    let shown = picked.map(move |picked| {
        downloads.filter(|row| row.text("crate").is_some_and(|name| picked.contains(&name)))
    });
    let pair = |name: &str, colour: &str| (name.to_string(), colour.to_string());
    let lines = dapp
        .line_chart(&shown, "date", "downloads")
        .series_by("crate");
    let bars = dapp
        .bar_chart(&shown, "date", "downloads")
        .series_by("crate")
        .horizontal();
    sleep(60).await;
    assert_eq!(
        legend_colours(lines.element()),
        [
            pair("serde", "dappr-s0"),
            pair("tokio", "dappr-s1"),
            pair("rand", "dappr-s2")
        ]
    );

    // Without the first, the others stay as they were: in the legend, the
    // marks, the dots of the read-out, and the read-out itself.
    picked.set(vec!["tokio", "rand"]);
    for el in [lines.element(), bars.element()] {
        assert_eq!(
            legend_colours(el),
            [pair("tokio", "dappr-s1"), pair("rand", "dappr-s2")]
        );
        assert_eq!(count(el, "svg .dappr-s0"), 0);
    }
    for marks in [".dappr-chart-line", ".dappr-chart-hover"] {
        assert_eq!(count(lines.element(), &format!("svg {marks}.dappr-s1")), 1);
        assert_eq!(count(lines.element(), &format!("svg {marks}.dappr-s2")), 1);
    }
    assert_eq!(count(bars.element(), "svg .dappr-chart-bars.dappr-s2"), 1);
    pointer_to(&lines, 0.9, 0.5);
    let row = one(lines.element(), ".dappr-chart-tooltip-row:last-child");
    assert!(row.text_content().unwrap().contains("rand"));
    assert!(row.query_selector(".dappr-s2").unwrap().is_some());

    // Nothing for a moment, as when the data loads again.
    picked.set(vec![]);
    picked.set(vec!["rand", "serde"]);
    assert_eq!(
        legend_colours(lines.element()),
        [pair("serde", "dappr-s0"), pair("rand", "dappr-s2")]
    );
}

/// Each crate's rows arrive on their own, in any order, as from
/// `fetch_texts`: the colours are those of the list.
#[wasm_bindgen_test]
fn test_colours_follow_the_series_order_not_who_arrives_first() {
    let dapp = Dapp::new();
    let picked = Signal::new(vec!["serde".to_string(), "tokio".into(), "rand".into()]);
    let table = |names: &[&str]| {
        let mut table = DTable::with_columns(&["date", "crate", "downloads"]);
        for name in names {
            table.push_row(("2026-03-01", *name, 1));
            table.push_row(("2026-03-02", *name, 2));
        }
        table
    };
    let pair = |name: &str, colour: &str| (name.to_string(), colour.to_string());
    let shown = Signal::new(DTable::new());
    let chart = dapp
        .line_chart(&shown, "date", "downloads")
        .series_by("crate")
        .series_order(&picked);
    let el = chart.element();

    shown.set(table(&["rand"]));
    assert_eq!(count(el, "svg .dappr-chart-line.dappr-s2"), 1);
    shown.set(table(&["rand", "serde", "tokio"]));
    let all = [
        pair("serde", "dappr-s0"),
        pair("tokio", "dappr-s1"),
        pair("rand", "dappr-s2"),
    ];
    assert_eq!(legend_colours(el), all);

    // Another list: serde goes, and syn, in its place, takes its colour.
    picked.set(vec!["syn".into(), "tokio".into(), "rand".into()]);
    shown.set(table(&["rand", "tokio"]));
    assert_eq!(legend_colours(el), all[1..]);
    shown.set(table(&["rand", "tokio", "syn"]));
    assert_eq!(legend_colours(el)[0], pair("syn", "dappr-s0"));
}

#[wasm_bindgen_test]
fn test_the_title_and_axis_labels_follow_a_signal() {
    let dapp = Dapp::new();
    let region = Signal::new("north".to_string());
    let unit = Signal::new("Units".to_string());
    let chart = dapp
        .line_chart(sales(), "month", &["north", "south"])
        .title(live!("Sales: {}", region))
        .x_label(&region)
        .y_label(&unit);
    let el = chart.element();
    assert_eq!(texts(el, "figcaption"), ["Sales: north"]);

    region.set("south".to_string());
    unit.set("Thousands".to_string());
    assert_eq!(texts(el, "figcaption"), ["Sales: south"]);
    let drawn = texts(el, "svg text");
    assert!(drawn.contains(&"south".to_string()), "{drawn:?}");
    assert!(drawn.contains(&"Thousands".to_string()), "{drawn:?}");
    assert!(!drawn.contains(&"Units".to_string()), "{drawn:?}");

    // Another title takes over, and an empty one takes no room.
    let chart = chart.title("Fixed");
    region.set("east".to_string());
    assert_eq!(texts(chart.element(), "figcaption"), ["Fixed"]);
    let chart = chart.title("");
    assert!(one(chart.element(), "figcaption").hidden());
}
