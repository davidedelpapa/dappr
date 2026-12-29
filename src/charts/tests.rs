//! Tests that draw charts with [`render`] and check the result.
use super::*;
use crate::data::table::{Cell, DTable};

fn sales() -> DTable {
    let mut table = DTable::with_columns(&["month", "north", "south"]);
    table.push_row(("Jan", 120, 80));
    table.push_row(("Feb", 150, 95));
    table.push_row(("Mar", 90, 140));
    table.push_row(("Apr", 200, 130));
    table
}

#[test]
fn text_from_data_is_escaped() {
    let mut table = DTable::with_columns(&["<x>", "a&b"]);
    table.push_row(("<script>alert(1)</script>", 1));
    table.push_row(("\"quoted\"", 2));
    let plot = render(
        &ChartSpec::new(ChartKind::Bar, "<x>", &["a&b"]),
        &table,
        600.0,
    );
    assert!(!plot.svg.contains("<script>"));
    assert!(plot.svg.contains("&lt;script&gt;"));
    assert!(plot.svg.contains("a&amp;b"));
    assert!(!plot.svg.contains("\"quoted\""));
}

#[test]
fn line_chart_places_rows_left_to_right_and_values_bottom_to_top() {
    let plot = render(
        &ChartSpec::new(ChartKind::Line, "month", &["north", "south"]),
        &sales(),
        640.0,
    );
    let layout = plot.layout.unwrap();
    assert_eq!(layout.rows.len(), 4);
    assert!(layout.rows.windows(2).all(|w| w[0].x < w[1].x));
    assert_eq!(layout.rows[0].label, "Jan");
    let north = &layout.series[0];
    assert_eq!(north.name, "north");
    // 200 (Apr) is higher on screen than 90 (Mar): smaller y.
    assert!(north.points[3].unwrap().y < north.points[2].unwrap().y);
    assert_eq!(north.points[1].unwrap().value, 150.0);
    // Two lines, two colours, in the order given.
    assert_eq!(plot.svg.matches("class=\"dappr-chart-line").count(), 2);
    assert!(plot.svg.contains("dappr-chart-line dappr-s0"));
    assert!(plot.svg.contains("dappr-chart-line dappr-s1"));
    assert!(plot.note.is_none());
}

#[test]
fn line_end_labels_appear_only_when_they_fit() {
    let spec = ChartSpec::new(ChartKind::Line, "month", &["north", "south"]);
    // Ends at 200 and 130: far apart, so both lines are named.
    let apart = render(&spec, &sales(), 640.0);
    assert!(apart.svg.contains("dappr-chart-end-labels"));
    assert!(apart.svg.contains(">north</text>"));

    // Same end value: the labels would sit on top of each other.
    let mut close = sales();
    close.push_row(("May", 100, 101));
    assert!(
        !render(&spec, &close, 640.0)
            .svg
            .contains("dappr-chart-end-labels")
    );

    // One series needs no name beside it.
    let single = render(
        &ChartSpec::new(ChartKind::Line, "month", &["north"]),
        &sales(),
        640.0,
    );
    assert!(!single.svg.contains("dappr-chart-end-labels"));
}

#[test]
fn missing_values_break_the_line() {
    let mut table = DTable::with_columns(&["t", "v"]);
    table.push_row(("a", 1));
    table.push_row(("b", 2));
    table.push_row(("c", None::<f64>));
    table.push_row(("d", 4));
    let plot = render(&ChartSpec::new(ChartKind::Line, "t", &["v"]), &table, 600.0);
    let layout = plot.layout.unwrap();
    assert!(layout.series[0].points[2].is_none());
    // Two separate strokes (two "move to" commands) and one lone dot.
    let path = plot
        .svg
        .split("dappr-chart-line dappr-s0\" d=\"")
        .nth(1)
        .unwrap();
    let path = &path[..path.find('"').unwrap()];
    assert_eq!(path.matches('M').count(), 2);
    assert_eq!(
        plot.svg
            .matches("class=\"dappr-chart-dot dappr-s0\"")
            .count(),
        1
    );
}

#[test]
fn bars_start_at_zero_stay_thin_and_keep_a_gap() {
    let plot = render(
        &ChartSpec::new(ChartKind::Bar, "month", &["north", "south"]),
        &sales(),
        640.0,
    );
    // The axis includes zero even though the smallest value is 80.
    assert!(plot.svg.contains(">0</text>"));
    let layout = plot.layout.unwrap();
    // One <path> per value.
    assert_eq!(plot.svg.matches("<path d=\"M").count(), 8);
    // First bar of each series in the first category: 24px wide, 2px apart.
    let xs: Vec<f64> = plot
        .svg
        .split("<path d=\"M")
        .skip(1)
        .map(|p| p[..p.find(',').unwrap()].parse().unwrap())
        .collect();
    let (north_jan, south_jan) = (xs[0], xs[4]);
    assert!((south_jan - north_jan - 26.0).abs() < 0.11);
    // The pair is centred on its category.
    assert!(((north_jan + south_jan + 24.0) / 2.0 - layout.rows[0].x).abs() < 0.11);
}

#[test]
fn bars_handle_negative_values() {
    let mut table = DTable::with_columns(&["k", "v"]);
    table.push_row(("a", 5));
    table.push_row(("b", -3));
    let plot = render(&ChartSpec::new(ChartKind::Bar, "k", &["v"]), &table, 600.0);
    let layout = plot.layout.unwrap();
    let (up, down) = (
        layout.series[0].points[0].unwrap().y,
        layout.series[0].points[1].unwrap().y,
    );
    // Zero sits between the two bar ends.
    let zero = plot.svg.split("dappr-chart-baseline").nth(1).unwrap();
    let zero: f64 = zero
        .split("y1=\"")
        .nth(1)
        .unwrap()
        .split('"')
        .next()
        .unwrap()
        .parse()
        .unwrap();
    assert!(up < zero && zero < down);
}

#[test]
fn numeric_x_is_a_number_line_for_lines_and_scatter() {
    let mut table = DTable::with_columns(&["x", "y"]);
    table.push_row((0, 1));
    table.push_row((1, 2));
    table.push_row((10, 3));
    for kind in [ChartKind::Line, ChartKind::Scatter] {
        let layout = render(&ChartSpec::new(kind, "x", &["y"]), &table, 600.0)
            .layout
            .unwrap();
        let gap_small = layout.rows[1].x - layout.rows[0].x;
        let gap_large = layout.rows[2].x - layout.rows[1].x;
        assert!((gap_large / gap_small - 9.0).abs() < 1e-6, "{kind:?}");
    }
    // A bar chart treats the same column as categories: evenly spaced.
    let layout = render(&ChartSpec::new(ChartKind::Bar, "x", &["y"]), &table, 600.0)
        .layout
        .unwrap();
    let gaps = (
        layout.rows[1].x - layout.rows[0].x,
        layout.rows[2].x - layout.rows[1].x,
    );
    assert!((gaps.0 - gaps.1).abs() < 1e-6);
}

#[test]
fn scatter_dots_at_round_extremes_stay_inside_the_plot() {
    let mut table = DTable::with_columns(&["units", "revenue"]);
    table.push_row((1, 0));
    table.push_row((4, 900));
    table.push_row((8, 2000));
    let plot = render(
        &ChartSpec::new(ChartKind::Scatter, "units", &["revenue"]),
        &table,
        600.0,
    );
    let layout = plot.layout.unwrap();
    let ys: Vec<f64> = layout.series[0]
        .points
        .iter()
        .flatten()
        .map(|p| p.y)
        .collect();
    // 2,000 is round, but the axis goes on past it.
    assert!(plot.svg.contains(">2,500</text>"), "{}", plot.svg);
    assert!(ys.iter().all(|y| *y > layout.top + 20.0), "{ys:?}");
    // Revenue is never negative, so the axis still starts at zero.
    assert!(plot.svg.contains(">0</text>"));
    assert!(!plot.svg.contains(">-"));
}

#[test]
fn series_limits_are_applied_and_reported() {
    let names: Vec<String> = (0..10).map(|i| format!("s{i}")).collect();
    let mut headers = vec!["x"];
    headers.extend(names.iter().map(String::as_str));
    let mut table = DTable::with_columns(&headers);
    table.push_row((0..11).collect::<Vec<i32>>());
    table.push_row((1..12).collect::<Vec<i32>>());
    let y: Vec<&str> = names.iter().map(String::as_str).collect();

    let line = render(&ChartSpec::new(ChartKind::Line, "x", &y), &table, 600.0);
    assert_eq!(line.layout.unwrap().series.len(), MAX_SERIES);
    assert_eq!(line.note.unwrap(), "Showing the first 8 of 10 series");
    assert!(!line.svg.contains("dappr-s8"));

    let scatter = render(&ChartSpec::new(ChartKind::Scatter, "x", &y), &table, 600.0);
    assert_eq!(scatter.layout.unwrap().series.len(), MAX_SCATTER_SERIES);
    assert!(
        scatter
            .note
            .unwrap()
            .starts_with("Showing the first 3 of 10 series")
    );
}

#[test]
fn problems_are_explained_instead_of_drawn() {
    let table = sales();
    let no_x = render(
        &ChartSpec::new(ChartKind::Line, "nope", &["north"]),
        &table,
        600.0,
    );
    assert!(no_x.layout.is_none());
    assert!(no_x.svg.contains("No column named &quot;nope&quot;"));
    let no_y = render(
        &ChartSpec::new(ChartKind::Line, "month", &["nope"]),
        &table,
        600.0,
    );
    assert!(no_y.svg.contains("No column named &quot;nope&quot;"));
    let text_x = render(
        &ChartSpec::new(ChartKind::Scatter, "month", &["north"]),
        &table,
        600.0,
    );
    assert!(text_x.svg.contains("A scatter chart needs numbers"));
    let empty = render(
        &ChartSpec::new(ChartKind::Bar, "month", &["north"]),
        &table.filter(|_| false),
        600.0,
    );
    assert!(empty.svg.contains("No data to plot"));
    let text_y = render(
        &ChartSpec::new(ChartKind::Bar, "north", &["month"]),
        &table,
        600.0,
    );
    assert!(text_y.svg.contains("No numbers to plot"));
}

#[test]
fn crowded_category_labels_are_thinned() {
    let mut table = DTable::with_columns(&["day", "v"]);
    for day in 1..=60 {
        table.push_row((format!("2026-01-{day:02}"), day));
    }
    let plot = render(
        &ChartSpec::new(ChartKind::Line, "day", &["v"]),
        &table,
        500.0,
    );
    let labels = plot.svg.matches(">2026-01-").count();
    assert!(labels > 1 && labels < 10, "{labels} labels drawn");
}

#[test]
fn large_axes_use_compact_labels() {
    let mut table = DTable::with_columns(&["k", "v"]);
    table.push_row(("a", 12_000));
    table.push_row(("b", 48_000));
    let plot = render(&ChartSpec::new(ChartKind::Bar, "k", &["v"]), &table, 600.0);
    assert!(plot.svg.contains(">50K</text>"));
    assert!(!plot.svg.contains("50,000"));
}

// ---- Dates ----

#[test]
fn dates_on_x_are_placed_by_time_not_by_row() {
    let mut table = DTable::with_columns(&["day", "v"]);
    table.push_row(("2026-01-01", 1));
    table.push_row(("2026-01-02", 2));
    table.push_row(("2026-01-11", 3)); // nine days later
    for kind in [ChartKind::Line, ChartKind::Area, ChartKind::Scatter] {
        let plot = render(&ChartSpec::new(kind, "day", &["v"]), &table, 640.0);
        let layout = plot.layout.unwrap();
        let gap_small = layout.rows[1].x - layout.rows[0].x;
        let gap_large = layout.rows[2].x - layout.rows[1].x;
        assert!((gap_large / gap_small - 9.0).abs() < 1e-6, "{kind:?}");
        // The read-out keeps the date as written.
        assert_eq!(layout.rows[2].label, "2026-01-11");
        assert!(
            plot.svg.contains(">Jan "),
            "{kind:?} should have date ticks"
        );
    }
    // A bar chart keeps dates as evenly spaced categories.
    let layout = render(
        &ChartSpec::new(ChartKind::Bar, "day", &["v"]),
        &table,
        640.0,
    )
    .layout
    .unwrap();
    let gaps = (
        layout.rows[1].x - layout.rows[0].x,
        layout.rows[2].x - layout.rows[1].x,
    );
    assert!((gaps.0 - gaps.1).abs() < 1e-6);
}

#[test]
fn text_that_is_only_partly_dates_stays_categories() {
    let mut table = DTable::with_columns(&["when", "v"]);
    table.push_row(("2026-01-01", 1));
    table.push_row(("later", 2));
    table.push_row(("2026-01-11", 3));
    let layout = render(
        &ChartSpec::new(ChartKind::Line, "when", &["v"]),
        &table,
        640.0,
    )
    .layout
    .unwrap();
    let gaps = (
        layout.rows[1].x - layout.rows[0].x,
        layout.rows[2].x - layout.rows[1].x,
    );
    assert!((gaps.0 - gaps.1).abs() < 1e-6);
}

// ---- Area ----

#[test]
fn area_chart_fills_down_to_zero() {
    let mut table = DTable::with_columns(&["t", "v"]);
    table.push_row(("a", 120));
    table.push_row(("b", 150));
    table.push_row(("c", 90));
    let plot = render(&ChartSpec::new(ChartKind::Area, "t", &["v"]), &table, 600.0);
    // Zero is on the axis even though the smallest value is 90.
    assert!(plot.svg.contains(">0</text>"));
    assert_eq!(plot.svg.matches("class=\"dappr-chart-area").count(), 1);
    assert_eq!(plot.svg.matches("class=\"dappr-chart-line").count(), 1);
    // The fill is a closed shape that touches the baseline at both ends.
    let fill = plot
        .svg
        .split("dappr-chart-area dappr-s0\" d=\"")
        .nth(1)
        .unwrap();
    let fill = &fill[..fill.find('"').unwrap()];
    let baseline: f64 = plot
        .svg
        .split("dappr-chart-baseline")
        .nth(1)
        .unwrap()
        .split("y1=\"")
        .nth(1)
        .unwrap()
        .split('"')
        .next()
        .unwrap()
        .parse()
        .unwrap();
    assert!(fill.starts_with('M') && fill.ends_with('Z'));
    assert_eq!(fill.matches(&format!(",{baseline:.1}")).count(), 2);
    // A line chart of the same data does not force zero.
    let line = render(&ChartSpec::new(ChartKind::Line, "t", &["v"]), &table, 600.0);
    assert!(!line.svg.contains(">0</text>"));
    assert!(!line.svg.contains("dappr-chart-area"));
}

// ---- Stacked bars ----

fn stacked_spec() -> ChartSpec {
    let mut spec = ChartSpec::new(ChartKind::Bar, "month", &["north", "south"]);
    spec.stacked = true;
    spec
}

#[test]
fn stacked_bars_pile_up_and_the_axis_covers_the_total() {
    let plot = render(&stacked_spec(), &sales(), 640.0);
    let layout = plot.layout.unwrap();
    let (north, south) = (&layout.series[0], &layout.series[1]);
    for row in 0..4 {
        let (n, s) = (north.points[row].unwrap(), south.points[row].unwrap());
        // South sits on top of north: its top is higher on screen.
        assert!(s.y < n.y);
        // Each point still reports its own value, not the running total.
        assert!(s.value <= 140.0);
    }
    // Largest total is Apr: 200 + 130 = 330, so the axis reaches past 300.
    assert!(plot.svg.contains(">400</text>") || plot.svg.contains(">350</text>"));
    // Side by side, the same data only needs to reach 200.
    let grouped = render(
        &ChartSpec::new(ChartKind::Bar, "month", &["north", "south"]),
        &sales(),
        640.0,
    );
    assert!(!grouped.svg.contains(">350</text>") && !grouped.svg.contains(">400</text>"));
}

#[test]
fn stacked_segments_share_one_column_with_a_gap_and_one_rounded_end() {
    let plot = render(&stacked_spec(), &sales(), 640.0);
    let layout = plot.layout.clone().unwrap();
    let paths: Vec<&str> = plot
        .svg
        .split("<path d=\"")
        .skip(1)
        .map(|p| &p[..p.find('"').unwrap()])
        .collect();
    assert_eq!(paths.len(), 8);
    let start = |path: &str| -> (f64, f64) {
        let (x, y) = path[1..path.find('L').unwrap()].split_once(',').unwrap();
        (x.parse().unwrap(), y.parse().unwrap())
    };
    let (north_jan, south_jan) = (start(paths[0]), start(paths[4]));
    // Same column...
    assert_eq!(north_jan.0, south_jan.0);
    // ...with the upper segment starting 2px above the top of the lower.
    let north_top = layout.series[0].points[0].unwrap().y;
    assert!((north_top - south_jan.1 - 2.0).abs() < 0.11);
    // The lower segment is square (no curve of any size); the top is rounded.
    let has_curve = |path: &str| {
        let after_q = path.split('Q').nth(1).unwrap();
        let (control, end) = after_q.split_once(' ').unwrap();
        let end = &end[..end.find('L').unwrap()];
        control != end
    };
    assert!(
        !has_curve(paths[0]),
        "lower segment should be square: {}",
        paths[0]
    );
    assert!(
        has_curve(paths[4]),
        "top segment should be rounded: {}",
        paths[4]
    );
}

#[test]
fn stacked_bars_put_negatives_below_zero() {
    let mut table = DTable::with_columns(&["k", "gain", "loss"]);
    table.push_row(("a", 5, -3));
    table.push_row(("b", 2, -6));
    let mut spec = ChartSpec::new(ChartKind::Bar, "k", &["gain", "loss"]);
    spec.stacked = true;
    let plot = render(&spec, &table, 600.0);
    let layout = plot.layout.unwrap();
    let zero: f64 = plot
        .svg
        .split("dappr-chart-baseline")
        .nth(1)
        .unwrap()
        .split("y1=\"")
        .nth(1)
        .unwrap()
        .split('"')
        .next()
        .unwrap()
        .parse()
        .unwrap();
    assert!(layout.series[0].points[0].unwrap().y < zero);
    assert!(layout.series[1].points[0].unwrap().y > zero);
    // The axis reaches below the lowest stack (-6) and above the highest (5).
    let ticks: Vec<f64> = plot
        .svg
        .split("text-anchor=\"end\">")
        .skip(1)
        .filter_map(|t| t[..t.find('<').unwrap()].parse().ok())
        .collect();
    let (lowest, highest) = (
        ticks.iter().copied().fold(f64::INFINITY, f64::min),
        ticks.iter().copied().fold(f64::NEG_INFINITY, f64::max),
    );
    assert!(lowest <= -6.0 && highest >= 5.0, "ticks {ticks:?}");
}

// ---- Histogram ----

#[test]
fn histogram_counts_rows_in_tidy_ranges() {
    let mut table = DTable::with_columns(&["minutes"]);
    for v in [1, 2, 2, 3, 11, 12, 13, 14, 15, 28, 30] {
        table.push_row([v]);
    }
    let mut spec = ChartSpec::new(ChartKind::Histogram, "minutes", &[]);
    spec.bins = 3;
    let binned = histogram_table(&table, "minutes", 3).unwrap();
    assert_eq!(binned.headers(), vec!["from", "to", "rows"]);
    let rows: Vec<(f64, f64, f64)> = binned
        .rows()
        .map(|r| {
            (
                r.number("from").unwrap(),
                r.number("to").unwrap(),
                r.number("rows").unwrap(),
            )
        })
        .collect();
    assert_eq!(
        rows,
        vec![(0.0, 10.0, 4.0), (10.0, 20.0, 5.0), (20.0, 30.0, 2.0)]
    );
    // Every row is counted exactly once, the largest value included.
    assert_eq!(rows.iter().map(|r| r.2).sum::<f64>(), 11.0);

    let plot = render(&spec, &table, 600.0);
    let layout = plot.layout.unwrap();
    assert_eq!(layout.kind, ChartKind::Histogram);
    assert_eq!(layout.rows.len(), 3);
    assert_eq!(layout.rows[1].label, "10 \u{2013} 20");
    assert_eq!(layout.series[0].name, "rows");
    assert_eq!(layout.series[0].points[1].unwrap().value, 5.0);
    // Bars touch, less a 2px gap: each is as wide as its range.
    let xs: Vec<f64> = plot
        .svg
        .split("<path d=\"M")
        .skip(1)
        .map(|p| p[..p.find(',').unwrap()].parse().unwrap())
        .collect();
    assert_eq!(xs.len(), 3);
    assert!(((xs[1] - xs[0]) - layout.band).abs() < 0.11);
    // The axis is labelled at the edges of the ranges.
    for edge in ["0", "10", "20", "30"] {
        assert!(
            plot.svg.contains(&format!(">{edge}</text>")),
            "missing edge {edge}"
        );
    }
}

#[test]
fn edge_tick_labels_stay_inside_the_drawing() {
    let mut table = DTable::with_columns(&["v"]);
    for v in [100, 900, 1_900] {
        table.push_row([v]);
    }
    let mut spec = ChartSpec::new(ChartKind::Histogram, "v", &[]);
    spec.bins = 2;
    let plot = render(&spec, &table, 300.0);
    // The label at the right edge ends at the edge instead of being
    // centred on it and cut in half.
    let last = plot
        .svg
        .rsplit("text-anchor=\"")
        .find(|t| t.contains(">2,000<"))
        .unwrap();
    assert!(last.starts_with("end\""), "{last}");
}

#[test]
fn histogram_counts_use_whole_number_ticks() {
    let mut table = DTable::with_columns(&["v"]);
    table.push_row([1.0]);
    table.push_row([9.0]);
    let plot = render(
        &ChartSpec::new(ChartKind::Histogram, "v", &[]),
        &table,
        600.0,
    );
    assert!(!plot.svg.contains(">0.5</text>"));
    assert!(plot.svg.contains(">1</text>"));

    // A tallest bar of 12 rows: steps of 5, not 2.5.
    let mut table = DTable::with_columns(&["v"]);
    for _ in 0..12 {
        table.push_row([1.0]);
    }
    table.push_row([9.0]);
    let plot = render(
        &ChartSpec::new(ChartKind::Histogram, "v", &[]),
        &table,
        600.0,
    );
    assert!(!plot.svg.contains(">2.5</text>"), "{}", plot.svg);
    assert!(plot.svg.contains(">5</text>") && plot.svg.contains(">10</text>"));
}

#[test]
fn histogram_handles_odd_inputs() {
    // One distinct value.
    let mut same = DTable::with_columns(&["v"]);
    for _ in 0..4 {
        same.push_row([7]);
    }
    let binned = histogram_table(&same, "v", 0).unwrap();
    assert_eq!(binned.column("rows").unwrap().sum(), 4.0);
    // Text, missing values and missing columns.
    let mut text = DTable::with_columns(&["v"]);
    text.push_row(["a"]);
    assert!(histogram_table(&text, "v", 0).is_none());
    assert!(histogram_table(&text, "nope", 0).is_none());
    let plot = render(
        &ChartSpec::new(ChartKind::Histogram, "v", &[]),
        &text,
        600.0,
    );
    assert!(plot.svg.contains("A histogram needs numbers"));
    // Without a number of bins, more data gets more bars, within limits.
    let mut many = DTable::with_columns(&["v"]);
    for i in 0..1000 {
        many.push_row([f64::from(i) * 0.37]);
    }
    let bars = histogram_table(&many, "v", 0).unwrap().n_rows();
    assert!((5..=30).contains(&bars), "{bars} bars");
}

// ---- More date forms ----

#[test]
fn a_date_format_puts_ambiguous_dates_on_a_time_axis() {
    let mut table = DTable::with_columns(&["day", "v"]);
    table.push_row(("01/02/2026", 1)); // 1 Feb
    table.push_row(("02/02/2026", 2)); // 2 Feb
    table.push_row(("11/02/2026", 3)); // 11 Feb
    let mut spec = ChartSpec::new(ChartKind::Line, "day", &["v"]);
    // Without a format these are not read as dates: evenly spaced.
    let plain = render(&spec, &table, 640.0).layout.unwrap();
    assert!(
        ((plain.rows[2].x - plain.rows[1].x) - (plain.rows[1].x - plain.rows[0].x)).abs() < 1e-6
    );
    spec.date_format = Some("%d/%m/%Y".to_string());
    let dated = render(&spec, &table, 640.0).layout.unwrap();
    let ratio = (dated.rows[2].x - dated.rows[1].x) / (dated.rows[1].x - dated.rows[0].x);
    assert!((ratio - 9.0).abs() < 1e-6);
}

// ---- Time offsets ----

/// One day of readings, midnight to midnight in New York, with `offset` on
/// the last one.
fn new_york_day(last_offset: &str) -> DTable {
    let mut table = DTable::with_columns(&["time", "v"]);
    table.push_row(("2026-03-05T00:00-05:00", 1));
    table.push_row(("2026-03-05T12:00-05:00", 2));
    table.push_row((format!("2026-03-05T{}", last_offset).as_str(), 3));
    table
}

#[test]
fn the_time_axis_is_drawn_in_the_offset_the_times_share() {
    let spec = ChartSpec::new(ChartKind::Line, "time", &["v"]);
    // All at -05:00: ticks on New York's midnight and hours.
    let plot = render(&spec, &new_york_day("23:59-05:00"), 640.0);
    assert!(plot.svg.contains(">Mar 5<"), "local midnight is a tick");
    // The read-out shows each time as written.
    assert_eq!(plot.layout.unwrap().rows[0].label, "2026-03-05T00:00-05:00");

    // Different offsets: UTC, where the day starts at 05:00, so the first
    // midnight is not on the axis.
    let mixed = render(&spec, &new_york_day("23:59-04:00"), 640.0);
    assert!(!mixed.svg.contains(">Mar 5<"));

    // Asked for UTC, or another offset: that, whatever the data.
    let mut utc = spec.clone();
    utc.time_offset = Some(0);
    assert!(
        !render(&utc, &new_york_day("23:59-05:00"), 640.0)
            .svg
            .contains(">Mar 5<")
    );
    let mut fixed = spec;
    fixed.time_offset = Some(-300);
    assert!(
        render(&fixed, &new_york_day("23:59-04:00"), 640.0)
            .svg
            .contains(">Mar 5<")
    );
}

// ---- Horizontal bars ----

fn horizontal(y: &[&str], stacked: bool) -> ChartSpec {
    let mut spec = ChartSpec::new(ChartKind::Bar, "month", y);
    spec.horizontal = true;
    spec.stacked = stacked;
    spec
}

#[test]
fn horizontal_bars_run_rightwards_from_a_shared_zero() {
    let plot = render(&horizontal(&["north"], false), &sales(), 640.0);
    let layout = plot.layout.unwrap();
    assert!(layout.horizontal);
    // Categories run top to bottom, in table order.
    assert!(layout.rows.windows(2).all(|w| w[0].x < w[1].x));
    assert_eq!(layout.rows[0].label, "Jan");
    // A larger value reaches further right: 200 (Apr) beyond 90 (Mar).
    let north = &layout.series[0];
    assert!(north.points[3].unwrap().y > north.points[2].unwrap().y);
    // Every bar starts at the same x, the zero line.
    let starts: Vec<f64> = plot
        .svg
        .split("<path d=\"M")
        .skip(1)
        .map(|p| p[..p.find(',').unwrap()].parse().unwrap())
        .collect();
    assert_eq!(starts.len(), 4);
    assert!(starts.iter().all(|x| (x - starts[0]).abs() < 0.11));
    assert!(plot.svg.contains(">0</text>"));
    // Category names sit to the left of the bars.
    assert!(plot.svg.contains("text-anchor=\"end\">Jan</text>"));
}

#[test]
fn horizontal_bars_grow_taller_with_more_categories() {
    let height = |rows: usize| -> f64 {
        let mut table = DTable::with_columns(&["name", "v"]);
        for i in 0..rows {
            table.push_row((format!("Category number {i}"), i as f64));
        }
        let mut spec = ChartSpec::new(ChartKind::Bar, "name", &["v"]);
        spec.horizontal = true;
        let svg = render(&spec, &table, 640.0).svg;
        svg.split("height=\"")
            .nth(1)
            .unwrap()
            .split('"')
            .next()
            .unwrap()
            .parse()
            .unwrap()
    };
    assert_eq!(height(4), 320.0);
    // Forty categories do not fit in 320px at a readable size.
    assert!(height(40) > 800.0);
}

#[test]
fn horizontal_labels_are_shortened_to_leave_room_for_the_bars() {
    let mut table = DTable::with_columns(&["name", "v"]);
    table.push_row(("An extremely long category name that goes on and on", 5));
    table.push_row(("Short", 3));
    let mut spec = ChartSpec::new(ChartKind::Bar, "name", &["v"]);
    spec.horizontal = true;
    let plot = render(&spec, &table, 300.0);
    let layout = plot.layout.unwrap();
    assert!(layout.left <= 300.0 * 0.4 + 1e-9);
    assert!(plot.svg.contains('\u{2026}'));
    // The read-out keeps the full name.
    assert!(layout.rows[0].label.ends_with("on and on"));
}

#[test]
fn horizontal_bars_can_be_grouped_or_stacked() {
    let grouped = render(&horizontal(&["north", "south"], false), &sales(), 640.0);
    let stacked = render(&horizontal(&["north", "south"], true), &sales(), 640.0);
    let first = |plot: &Plot, i: usize| -> (f64, f64) {
        let path = plot.svg.split("<path d=\"M").nth(i + 1).unwrap();
        let (x, y) = path[..path.find('L').unwrap()].split_once(',').unwrap();
        (x.parse().unwrap(), y.parse().unwrap())
    };
    // Grouped: both start at zero, one below the other.
    let (north, south) = (first(&grouped, 0), first(&grouped, 4));
    assert_eq!(north.0, south.0);
    assert!(south.1 > north.1);
    // Stacked: same row, the second starting 2px after the first ends.
    let (north, south) = (first(&stacked, 0), first(&stacked, 4));
    assert_eq!(north.1, south.1);
    let north_end = stacked.layout.as_ref().unwrap().series[0].points[0]
        .unwrap()
        .y;
    assert!((south.0 - north_end - 2.0).abs() < 0.11);
    // The axis covers the total (Apr: 330) when stacked.
    let south_end = stacked.layout.as_ref().unwrap().series[1].points[3].unwrap();
    assert!(south_end.y <= stacked.layout.as_ref().unwrap().right + 1e-9);
    assert_eq!(south_end.value, 130.0);
}

// ---- series_by -------------------------------------------------------------

/// Downloads per day and crate, as a long table: one row per crate per day,
/// with serde's days listed before tokio's, which start a day earlier.
fn downloads() -> DTable {
    let mut table = DTable::with_columns(&["date", "crate", "downloads"]);
    table.push_row(("2026-03-02", "serde", 410));
    table.push_row(("2026-03-03", "serde", 430));
    table.push_row(("2026-03-04", "serde", 470));
    table.push_row(("2026-03-01", "tokio", 240));
    table.push_row(("2026-03-02", "tokio", 250));
    table.push_row(("2026-03-04", "tokio", 290));
    table
}

fn split_by(kind: ChartKind, x: &str, y: &[&str], by: &str) -> ChartSpec {
    let mut spec = ChartSpec::new(kind, x, y);
    spec.series_by = Some(by.to_string());
    spec
}

/// The path of series `index`'s line.
fn line_path(svg: &str, index: usize) -> &str {
    let path = svg
        .split(&format!("dappr-chart-line dappr-s{index}\" d=\""))
        .nth(1)
        .unwrap();
    &path[..path.find('"').unwrap()]
}

#[test]
fn series_by_gives_a_series_per_value_in_order_along_x() {
    let spec = split_by(ChartKind::Line, "date", &["downloads"], "crate");
    let data = downloads();
    let prepared = prepare(&spec, &data).unwrap();
    // The series in the order they first appear; the dates in order, each
    // once, though tokio's first day came last in the data.
    assert_eq!(prepared.spec.y, ["serde", "tokio"]);
    assert_eq!(prepared.data.headers(), ["date", "serde", "tokio"]);
    let dates: Vec<String> = prepared
        .data
        .column("date")
        .unwrap()
        .cells()
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(
        dates,
        ["2026-03-01", "2026-03-02", "2026-03-03", "2026-03-04"]
    );
    let tokio: Vec<Option<f64>> = prepared
        .data
        .column("tokio")
        .unwrap()
        .cells()
        .iter()
        .map(Cell::as_f64)
        .collect();
    assert_eq!(tokio, [Some(240.0), Some(250.0), None, Some(290.0)]);

    let plot = render(&spec, &downloads(), 640.0);
    let layout = plot.layout.unwrap();
    assert_eq!(layout.series.len(), 2);
    assert_eq!(layout.series[1].name, "tokio");
    assert!(layout.rows.windows(2).all(|w| w[0].x < w[1].x));
    assert!(plot.svg.contains("Line chart of serde, tokio by date"));
}

#[test]
fn series_order_puts_the_series_in_the_order_given() {
    let data = downloads();
    let mut spec = split_by(ChartKind::Line, "date", &["downloads"], "crate");
    // A name without rows is not drawn.
    spec.series_order = ["rand", "tokio", "serde"].map(String::from).to_vec();
    let prepared = prepare(&spec, &data).unwrap();
    assert_eq!(prepared.data.headers(), ["date", "tokio", "serde"]);
    let first: Vec<Option<f64>> = ["tokio", "serde"]
        .iter()
        .map(|name| prepared.data.column(name).unwrap().cells()[0].as_f64())
        .collect();
    assert_eq!(first, [Some(240.0), None]);
    let layout = render(&spec, &data, 640.0).layout.unwrap();
    assert_eq!(layout.series[0].name, "tokio");
    assert_eq!(layout.series[0].points[0].unwrap().value, 240.0);

    // Series it does not name come after, as they first appear.
    spec.series_order = vec!["tokio".to_string()];
    assert_eq!(prepare(&spec, &data).unwrap().spec.y, ["tokio", "serde"]);

    // Of more series than can be drawn, the first ones named are.
    let mut table = DTable::with_columns(&["x", "group", "v"]);
    for group in 0..10 {
        table.push_row((1, format!("g{group}"), group));
    }
    let mut spec = split_by(ChartKind::Bar, "x", &["v"], "group");
    spec.series_order = vec!["g9".to_string(), "g8".to_string()];
    let prepared = prepare(&spec, &table).unwrap();
    assert_eq!(prepared.spec.drawn_series()[..3], ["g9", "g8", "g0"]);
}

#[test]
fn series_by_bridges_a_day_without_a_row_but_not_a_missing_value() {
    let spec = split_by(ChartKind::Line, "date", &["downloads"], "crate");
    // tokio has no row on the 3rd: its line passes over it, in one stroke.
    let plot = render(&spec, &downloads(), 640.0);
    assert_eq!(line_path(&plot.svg, 1).matches('M').count(), 1);
    assert_eq!(line_path(&plot.svg, 1).matches('L').count(), 2);
    assert!(!plot.svg.contains("dappr-chart-dot dappr-s1"));

    // A row whose value is missing still breaks the line.
    let mut gap = downloads();
    gap.push_row(("2026-03-03", "tokio", None::<f64>));
    let plot = render(&spec, &gap, 640.0);
    assert_eq!(line_path(&plot.svg, 1).matches('M').count(), 2);
}

#[test]
fn series_by_adds_up_rows_that_share_x_and_series() {
    let mut orders = DTable::with_columns(&["region", "product", "revenue"]);
    orders.push_row(("North", "Kettle", 10));
    orders.push_row(("South", "Kettle", 5));
    orders.push_row(("North", "Kettle", 7));
    orders.push_row(("North", "Grinder", 30));
    let spec = split_by(ChartKind::Bar, "region", &["revenue"], "product");
    let prepared = prepare(&spec, &orders).unwrap();
    // Categories keep the order they first appear in.
    assert_eq!(prepared.data.row(0).unwrap().text("region"), Some("North"));
    assert_eq!(prepared.data.row(0).unwrap().number("Kettle"), Some(17.0));
    assert_eq!(prepared.data.row(0).unwrap().number("Grinder"), Some(30.0));
    assert_eq!(prepared.data.row(1).unwrap().number("Grinder"), None);
    let plot = render(&spec, &orders, 640.0);
    assert_eq!(plot.layout.unwrap().series.len(), 2);
}

#[test]
fn series_by_keeps_every_row_of_a_scatter_chart() {
    let mut trips = DTable::with_columns(&["minutes", "km", "mode"]);
    trips.push_row((12, 3.1, "bike"));
    trips.push_row((12, 1.0, "walk"));
    trips.push_row((12, 3.4, "bike"));
    let spec = split_by(ChartKind::Scatter, "minutes", &["km"], "mode");
    let prepared = prepare(&spec, &trips).unwrap();
    assert_eq!(prepared.data.n_rows(), 3);
    assert_eq!(prepared.data.column("bike").unwrap().numbers().len(), 2);
}

#[test]
fn series_by_reports_what_it_cannot_split() {
    let data = downloads();
    let two_y = split_by(ChartKind::Line, "date", &["downloads", "crate"], "crate");
    assert_eq!(
        prepare(&two_y, &data).err().unwrap(),
        "Give one y column to split by \"crate\""
    );
    let no_column = split_by(ChartKind::Line, "date", &["downloads"], "name");
    assert_eq!(
        prepare(&no_column, &data).err().unwrap(),
        "No column named \"name\""
    );
    // The message is drawn in place of the chart.
    let plot = render(&no_column, &data, 640.0);
    assert!(plot.layout.is_none());
    assert!(plot.svg.contains("No column named &quot;name&quot;"));
}

#[test]
fn series_by_reports_series_past_the_limit_and_skips_rows_without_one() {
    let mut table = DTable::with_columns(&["x", "group", "v"]);
    for group in 0..10 {
        table.push_row((1, format!("g{group}"), group));
    }
    table.push_row((1, None::<f64>, 99));
    let plot = render(
        &split_by(ChartKind::Bar, "x", &["v"], "group"),
        &table,
        640.0,
    );
    assert_eq!(plot.note.unwrap(), "Showing the first 8 of 10 series");
    let values: Vec<f64> = plot
        .layout
        .unwrap()
        .series
        .iter()
        .map(|s| s.points[0].unwrap().value)
        .collect();
    assert!(!values.contains(&99.0));
}

#[test]
fn series_by_keeps_a_series_named_like_x_apart_from_x() {
    let mut table = DTable::with_columns(&["date", "crate", "downloads"]);
    table.push_row(("2026-03-01", "date", 5));
    table.push_row(("2026-03-02", "date", 6));
    let plot = render(
        &split_by(ChartKind::Line, "date", &["downloads"], "crate"),
        &table,
        640.0,
    );
    let layout = plot.layout.unwrap();
    assert_eq!(layout.rows.len(), 2);
    assert_eq!(layout.series[0].name, "date");
    assert_eq!(layout.series[0].points[1].unwrap().value, 6.0);
}

#[test]
fn series_by_names_numbers_as_they_are_written() {
    let mut table = DTable::with_columns(&["month", "year", "sales"]);
    table.push_row(("Jan", 2024, 5));
    table.push_row(("Jan", 2025, 7));
    let spec = split_by(ChartKind::Bar, "month", &["sales"], "year");
    assert_eq!(prepare(&spec, &table).unwrap().spec.y, ["2024", "2025"]);
}

#[test]
fn series_by_is_ignored_by_a_histogram() {
    let mut table = DTable::with_columns(&["minutes", "mode"]);
    table.push_row((12, "bike"));
    table.push_row((30, "walk"));
    let mut spec = ChartSpec::new(ChartKind::Histogram, "minutes", &[]);
    spec.series_by = Some("mode".to_string());
    assert!(render(&spec, &table, 640.0).layout.is_some());
}

// ---- Log scales ------------------------------------------------------------

fn with_log(mut spec: ChartSpec, x: bool, y: bool) -> ChartSpec {
    spec.log_x = x;
    spec.log_y = y;
    spec
}

/// The text of every tick label in the drawing.
fn tick_labels(svg: &str) -> Vec<String> {
    let ticks = svg.split("<g class=\"dappr-chart-ticks\">").nth(1).unwrap();
    let ticks = &ticks[..ticks.find("</g>").unwrap()];
    ticks
        .split("<text")
        .skip(1)
        .filter_map(|t| Some(t[t.find('>')? + 1..t.find("</text>")?].to_string()))
        .collect()
}

#[test]
fn log_y_gives_each_power_of_ten_the_same_room() {
    let mut table = DTable::with_columns(&["step", "v"]);
    table.push_row(("a", 10));
    table.push_row(("b", 1_000));
    table.push_row(("c", 100_000));
    let spec = with_log(ChartSpec::new(ChartKind::Line, "step", &["v"]), false, true);
    let plot = render(&spec, &table, 640.0);
    let points: Vec<f64> = plot.layout.unwrap().series[0]
        .points
        .iter()
        .map(|p| p.unwrap().y)
        .collect();
    // Two powers of ten up each time: the same distance each time.
    assert!(((points[0] - points[1]) - (points[1] - points[2])).abs() < 0.5);
    let labels = tick_labels(&plot.svg);
    assert_eq!(labels[..4], ["10", "100", "1K", "10K"]);
    assert!(labels.contains(&"100K".to_string()));
    assert!(plot.note.is_none());
}

#[test]
fn log_y_leaves_out_zero_and_below_and_says_so() {
    let mut table = DTable::with_columns(&["step", "v"]);
    table.push_row(("a", 10));
    table.push_row(("b", 0));
    table.push_row(("c", -5));
    table.push_row(("d", 40));
    let spec = with_log(ChartSpec::new(ChartKind::Line, "step", &["v"]), false, true);
    let plot = render(&spec, &table, 640.0);
    assert_eq!(
        plot.note.as_deref(),
        Some("Left out 2 values at or below zero: a log scale cannot show them")
    );
    let layout = plot.layout.unwrap();
    assert!(layout.series[0].points[1].is_none() && layout.series[0].points[2].is_none());

    // With nothing above zero, the chart says so.
    let mut none = DTable::with_columns(&["step", "v"]);
    none.push_row(("a", 0));
    let plot = render(&spec, &none, 640.0);
    assert!(plot.svg.contains("No numbers above zero for a log scale"));
}

#[test]
fn log_y_bars_grow_from_the_bottom_of_the_axis() {
    let mut table = DTable::with_columns(&["crate", "downloads"]);
    table.push_row(("small", 20));
    table.push_row(("big", 2_000_000));
    let spec = with_log(
        ChartSpec::new(ChartKind::Bar, "crate", &["downloads"]),
        false,
        true,
    );
    let plot = render(&spec, &table, 640.0);
    let layout = plot.layout.unwrap();
    // The axis starts at the power of ten below the smallest value, so the
    // small bar still has some height, and the big one nearly fills the plot.
    let small = layout.series[0].points[0].unwrap().y;
    let big = layout.series[0].points[1].unwrap().y;
    assert!(small < layout.bottom - 5.0 && big < small);
    assert!(tick_labels(&plot.svg)[0] == "10");
    assert!(plot.svg.contains(&format!(
        "class=\"dappr-chart-baseline\" x1=\"{:.1}\" x2=\"{:.1}\" y1=\"{:.1}\"",
        layout.left, layout.right, layout.bottom
    )));
}

#[test]
fn log_x_spaces_numbers_by_their_ratio() {
    let mut table = DTable::with_columns(&["size", "time"]);
    table.push_row((1, 3.0));
    table.push_row((10, 4.0));
    table.push_row((100, 5.0));
    table.push_row((0, 6.0));
    let spec = with_log(
        ChartSpec::new(ChartKind::Scatter, "size", &["time"]),
        true,
        false,
    );
    let plot = render(&spec, &table, 640.0);
    let layout = plot.layout.unwrap();
    // The row at zero is left out; the others are evenly spaced.
    assert_eq!(layout.rows.len(), 3);
    let xs: Vec<f64> = layout.rows.iter().map(|r| r.x).collect();
    assert!(((xs[1] - xs[0]) - (xs[2] - xs[1])).abs() < 0.5);
    assert_eq!(
        plot.note.as_deref(),
        Some("Left out 1 value at or below zero: a log scale cannot show it")
    );
}

#[test]
fn log_x_is_ignored_by_dates_and_categories() {
    let spec = with_log(
        ChartSpec::new(ChartKind::Line, "month", &["north"]),
        true,
        false,
    );
    let plot = render(&spec, &sales(), 640.0);
    assert_eq!(plot.layout.unwrap().rows.len(), 4);
    assert!(plot.note.is_none());

    let mut visits = DTable::with_columns(&["day", "visits"]);
    visits.push_row(("2026-03-01", 5));
    visits.push_row(("2026-03-02", 7));
    visits.push_row(("2026-03-04", 9));
    let spec = with_log(
        ChartSpec::new(ChartKind::Line, "day", &["visits"]),
        true,
        false,
    );
    let layout = render(&spec, &visits, 640.0).layout.unwrap();
    // Still a time axis: two days' gap is twice one day's.
    let gap = |a: usize, b: usize| layout.rows[b].x - layout.rows[a].x;
    assert!((gap(1, 2) - 2.0 * gap(0, 1)).abs() < 0.5);
}

#[test]
fn a_log_x_histogram_has_ranges_even_on_the_log_scale() {
    let mut table = DTable::with_columns(&["downloads"]);
    for value in [3.0, 40.0, 55.0, 700.0, 8_000.0, 9_500.0, 120_000.0, 0.0] {
        table.push_row([value]);
    }
    let spec = with_log(
        ChartSpec::new(ChartKind::Histogram, "downloads", &[]),
        true,
        false,
    );
    let plot = render(&spec, &table, 640.0);
    let layout = plot.layout.unwrap();
    let counts: f64 = layout.series[0]
        .points
        .iter()
        .flatten()
        .map(|p| p.value)
        .sum();
    assert_eq!(counts, 7.0);
    // Equal widths on screen.
    let xs: Vec<f64> = layout.rows.iter().map(|r| r.x).collect();
    assert!(
        xs.windows(3)
            .all(|w| ((w[1] - w[0]) - (w[2] - w[1])).abs() < 0.5)
    );
    // Labelled at powers of ten.
    let labels = tick_labels(&plot.svg);
    assert!(labels.contains(&"1".to_string()) || labels.contains(&"10".to_string()));
    assert!(labels.iter().all(|l| {
        ["1", "10", "100", "1,000", "1K", "10K", "100K", "1M"].contains(&l.as_str())
            || l.parse::<f64>().is_ok()
    }));
    assert_eq!(
        plot.note.as_deref(),
        Some("Left out 1 value at or below zero: a log scale cannot show it")
    );

    // The table view's ranges are written with three figures at most.
    let table = histogram_table_named(&table, "downloads", 0, "rows", true).unwrap();
    for cell in table.column("from").unwrap().cells() {
        let text = cell.to_string();
        let digits = text
            .chars()
            .filter(char::is_ascii_digit)
            .collect::<String>();
        assert!(
            digits.trim_start_matches('0').trim_end_matches('0').len() <= 3,
            "{text}"
        );
    }
}

#[test]
fn a_log_y_histogram_does_not_count_empty_ranges_as_left_out() {
    let mut table = DTable::with_columns(&["minutes"]);
    for value in [1.0, 2.0, 2.5, 50.0] {
        table.push_row([value]);
    }
    let spec = with_log(
        ChartSpec::new(ChartKind::Histogram, "minutes", &[]),
        false,
        true,
    );
    let plot = render(&spec, &table, 640.0);
    assert!(plot.layout.is_some());
    assert!(plot.note.is_none());
}

#[test]
fn sideways_bars_put_their_length_on_a_log_scale() {
    let mut table = DTable::with_columns(&["crate", "downloads"]);
    table.push_row(("a", 10));
    table.push_row(("b", 1_000));
    table.push_row(("c", 100_000));
    table.push_row(("d", 0));
    let mut spec = with_log(
        ChartSpec::new(ChartKind::Bar, "crate", &["downloads"]),
        false,
        true,
    );
    spec.horizontal = true;
    let plot = render(&spec, &table, 640.0);
    let layout = plot.layout.unwrap();
    let ends: Vec<f64> = layout.series[0].points[..3]
        .iter()
        .map(|p| p.unwrap().y)
        .collect();
    assert!(((ends[1] - ends[0]) - (ends[2] - ends[1])).abs() < 0.5);
    assert!(layout.series[0].points[3].is_none());
    assert!(plot.note.unwrap().starts_with("Left out 1 value"));
}

#[test]
fn stacked_bars_on_a_log_scale_reach_their_totals() {
    let mut table = DTable::with_columns(&["month", "a", "b"]);
    table.push_row(("Jan", 90, 10));
    table.push_row(("Feb", 900, 100));
    let mut spec = with_log(
        ChartSpec::new(ChartKind::Bar, "month", &["a", "b"]),
        false,
        true,
    );
    spec.stacked = true;
    let plot = render(&spec, &table, 640.0);
    assert!(plot.note.is_none());
    // Totals of 100 and 1,000: the top segments end a power of ten apart,
    // and the first segments start at the bottom of the axis.
    let bars = plot.svg.split("dappr-chart-bars dappr-s1").nth(1).unwrap();
    assert_eq!(bars.matches("<path").count(), 2);
    let ticks = tick_labels(&plot.svg);
    assert!(ticks.contains(&"100".to_string()) && ticks.contains(&"1,000".to_string()));
}

/// The labels along x, in order.
fn x_labels(plot: &Plot) -> Vec<String> {
    let ticks = plot.svg.split("dappr-chart-ticks").nth(1).unwrap();
    let ticks = ticks.split("</g>").next().unwrap();
    ticks
        .split("<text ")
        .filter(|text| text.contains("text-anchor=\"middle\""))
        .map(|text| text.split(['>', '<']).nth(1).unwrap().to_string())
        .collect()
}

#[test]
fn years_on_x_are_written_plainly_and_never_halved() {
    let mut table = DTable::with_columns(&["year", "crates"]);
    for (year, crates) in [(2024, 1500), (2025, 1800), (2026, 2100)] {
        table.push_row((year, crates));
    }
    for kind in [ChartKind::Line, ChartKind::Area, ChartKind::Bar] {
        let plot = render(&ChartSpec::new(kind, "year", &["crates"]), &table, 900.0);
        assert_eq!(x_labels(&plot), ["2024", "2025", "2026"], "{kind:?}");
        let rows: Vec<&str> = plot
            .layout
            .as_ref()
            .unwrap()
            .rows
            .iter()
            .map(|row| row.label.as_str())
            .collect();
        assert_eq!(rows, ["2024", "2025", "2026"], "{kind:?}");
        // The values keep their separators.
        assert!(plot.svg.contains(">1,500<") || plot.svg.contains(">2,000<"));
    }

    // One year has a label too.
    let one = table.filter(|row| row.number("year") == Some(2025.0));
    let plot = render(
        &ChartSpec::new(ChartKind::Line, "year", &["crates"]),
        &one,
        900.0,
    );
    assert_eq!(x_labels(&plot), ["2025"]);

    // Numbers that are not years keep theirs.
    table.push_row((3000, 2500));
    let plot = render(
        &ChartSpec::new(ChartKind::Bar, "year", &["crates"]),
        &table,
        900.0,
    );
    assert_eq!(x_labels(&plot), ["2,024", "2,025", "2,026", "3,000"]);
}

#[test]
fn years_are_written_plainly_on_sideways_bars_and_histograms() {
    let mut table = DTable::with_columns(&["year", "crates"]);
    for i in 0..40 {
        table.push_row((2000 + i % 25, 1500 + i));
    }
    let mut sideways = ChartSpec::new(ChartKind::Bar, "year", &["crates"]);
    sideways.horizontal = true;
    let plot = render(&sideways, &table.head(3), 600.0);
    assert!(plot.svg.contains(">2001<") && !plot.svg.contains("2,001"));

    let plot = render(
        &ChartSpec::new(ChartKind::Histogram, "year", &[]),
        &table,
        600.0,
    );
    assert!(
        plot.layout.as_ref().unwrap().rows[0]
            .label
            .starts_with("2000 \u{2013} 200")
    );
    assert!(plot.svg.contains(">2000<") && !plot.svg.contains("2,000"));
}
