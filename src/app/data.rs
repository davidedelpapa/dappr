//! Showing data: tables, charts, headline figures, your own drawings.
//!
//! Load a [`DTable`] with `DTable::from_csv` or
//! `DTable::from_json` (or build one row by row), then show it with
//! [`Dapp::table`].
//!
//! Data can also arrive while the app runs: fetch it with
//! [`fetch_table`](crate::prelude::fetch_table), or let the user pick a file
//! with [`Dapp::file_upload`]. Both give a
//! `Signal<Loadable<DTable>>`, which [`Dapp::table`] accepts directly and
//! [`Dapp::load_status`] reports on.
use crate::app::Dapp;
use crate::charts::ChartKind;
use crate::communication::IntoSignal;
use crate::communication::signals::Signal;
use crate::components::chart::Chart;
use crate::components::drawing::{Canvas, Svg};
use crate::components::metric::Metric;
use crate::components::status::LoadStatus;
use crate::components::table::Table;
use crate::data::load::Loadable;
use crate::data::table::{DTable, IntoColumns};
use crate::framework::traits::Component;

/// Data
impl Dapp {
    /// Shows a table of data.
    ///
    /// Pass a `DTable` (or `&DTable`) for a fixed table, a `Signal<DTable>`
    /// for one that redraws when the data changes, or a
    /// `Signal<Loadable<DTable>>` for data being fetched or uploaded (shown
    /// empty until it arrives).
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// let mut scores = DTable::with_columns(&["player", "score"]);
    /// scores.push_row(("Ada", 97));
    /// scores.push_row(("Alan", 88));
    /// dapp.table(&scores);
    ///
    /// // Reactive: follows the checkbox.
    /// let best_first = dapp.checkbox("Best first", true);
    /// dapp.table(best_first.value().map(move |desc| scores.sort_by("score", *desc)));
    /// ```
    ///
    /// Long tables show their first 1000 rows; chain `.page_size(n)` to split
    /// them into pages, or `.max_rows(n)` to change how many are shown.
    pub fn table(&self, source: impl IntoSignal<DTable>) -> Table {
        let table = Table::new(source);
        self.append(table.element());
        table
    }

    /// A line that reports on data being loaded: a spinner while it loads,
    /// an error notice with the reason if it failed, nothing once it is
    /// there.
    ///
    /// The failure looks like [`error`](Dapp::error)'s notice, and a screen
    /// reader announces it at once.
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// let prices = fetch_table("prices.csv");
    /// dapp.load_status(&prices);
    /// dapp.table(&prices);
    /// ```
    pub fn load_status<T: Clone + 'static>(&self, source: &Signal<Loadable<T>>) -> LoadStatus {
        let status = LoadStatus::new(source);
        self.append(status.element());
        status
    }

    fn chart(
        &self,
        kind: ChartKind,
        source: impl IntoSignal<DTable>,
        x: &str,
        y: impl IntoColumns,
    ) -> Chart {
        let chart = Chart::new(kind, source, x, y);
        self.append(chart.element());
        chart
    }

    /// A line chart: how the `y` columns change along `x`. Use it when `x`
    /// has an order -- dates, steps, a measured quantity.
    ///
    /// `y` is one column's name, `"north"`, or a list of them,
    /// `&["north", "south"]`: one line each. The other charts take `y` the
    /// same way.
    ///
    /// Like [`table`](Dapp::table), `source` is a `DTable` for a fixed chart
    /// or a `Signal<DTable>` for one that follows the data. Chain `.title()`,
    /// `.x_label()`, `.y_label()` and `.height()` to adjust it.
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// let sales = DTable::from_csv("month,north,south\nJan,120,80\nFeb,150,95").unwrap();
    /// dapp.line_chart(&sales, "month", &["north", "south"])
    ///     .title("Monthly sales")
    ///     .y_label("Units");
    /// ```
    ///
    /// Up to 8 columns are drawn. Numbers on `x` are placed on a number
    /// line, and so are dates written like `2026-03-05`, `2026-03` or
    /// `2026-03-05 14:30`, which get a time axis. Other text is spaced
    /// evenly in row order.
    pub fn line_chart(
        &self,
        source: impl IntoSignal<DTable>,
        x: &str,
        y: impl IntoColumns,
    ) -> Chart {
        self.chart(ChartKind::Line, source, x, y)
    }

    /// An area chart: a line chart with the space down to zero lightly
    /// filled, for an amount that changes along `x`. The y-axis always
    /// includes zero. It reads best with one or two columns; with more,
    /// the fills overlap and a [`line_chart`](Dapp::line_chart) is clearer.
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// let visits = DTable::from_csv("day,visits\n2026-03-01,120\n2026-03-02,180").unwrap();
    /// dapp.area_chart(&visits, "day", "visits").title("Visits per day");
    /// ```
    pub fn area_chart(
        &self,
        source: impl IntoSignal<DTable>,
        x: &str,
        y: impl IntoColumns,
    ) -> Chart {
        self.chart(ChartKind::Area, source, x, y)
    }

    /// A histogram: how the values of one numeric column are spread. The
    /// values are grouped into ranges, and each bar shows how many rows
    /// fall in its range. Chain `.bins(n)` to ask for more or fewer bars.
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// let trips = DTable::from_csv("minutes\n12\n25\n8\n31\n14").unwrap();
    /// dapp.histogram(&trips, "minutes").title("Trip length").x_label("Minutes");
    /// ```
    pub fn histogram(&self, source: impl IntoSignal<DTable>, column: &str) -> Chart {
        self.chart(ChartKind::Histogram, source, column, &[])
    }

    /// A bar chart: the `y` columns compared across the categories in `x`.
    /// Bars always start at zero. Several `y` columns sit side by side, or
    /// on top of each other with `.stacked()`.
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// let sales = DTable::from_csv("region,revenue\nNorth,4916\nSouth,3875").unwrap();
    /// dapp.bar_chart(&sales, "region", "revenue").title("Revenue by region");
    /// ```
    pub fn bar_chart(
        &self,
        source: impl IntoSignal<DTable>,
        x: &str,
        y: impl IntoColumns,
    ) -> Chart {
        self.chart(ChartKind::Bar, source, x, y)
    }

    /// A scatter chart: one dot per row, to see how the `y` columns relate
    /// to `x`. `x` must hold numbers or dates, `y` numbers. Up to 3 `y`
    /// columns are drawn.
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// let trips = DTable::from_csv("minutes,km\n12,3.1\n25,7.4\n8,1.9").unwrap();
    /// dapp.scatter_chart(&trips, "minutes", "km");
    /// ```
    pub fn scatter_chart(
        &self,
        source: impl IntoSignal<DTable>,
        x: &str,
        y: impl IntoColumns,
    ) -> Chart {
        self.chart(ChartKind::Scatter, source, x, y)
    }

    /// A headline figure: a label and a large value. Use it when the point
    /// is one number -- a total, a count, a rate -- rather than a chart.
    ///
    /// `value` is text or a number, or a Signal of either to follow.
    /// Numbers are written as `format!("{}")` would; to choose how they
    /// read, format them (`format_compact` shortens large numbers to
    /// `12.9K`). Chain `.delta(change, suffix)` to show how much it moved.
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// # let orders = DTable::new();
    /// let [a, b] = dapp.columns();
    /// a.metric("Orders", orders.n_rows());
    /// b.metric("Revenue", format_compact(48_250.0))
    ///     .delta(12.5, "% vs last month");
    /// ```
    pub fn metric(&self, label: &str, value: impl IntoSignal<String>) -> Metric {
        let metric = Metric::new(label, value);
        self.append(metric.element());
        metric
    }

    /// Shows an SVG drawing from its text -- typically a chart made with a
    /// plotting crate that outputs SVG. Pass a `Signal<String>` to redraw
    /// when it changes.
    ///
    /// The text is inserted as markup: use it for SVG your own code
    /// produced, never for text that comes from a user.
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// dapp.svg(r#"<svg viewBox="0 0 100 40" width="200"><circle cx="20" cy="20" r="15"/></svg>"#);
    /// ```
    pub fn svg(&self, source: impl IntoSignal<String>) -> Svg {
        let svg = Svg::new(source);
        self.append(svg.element());
        svg
    }

    /// Adds a `<canvas>` of the given size in pixels, to draw on yourself or
    /// to hand to a library that draws on a canvas. See
    /// [`Canvas::draw`] and [`Canvas::draw_on`].
    pub fn canvas(&self, width: u32, height: u32) -> Canvas {
        let canvas = Canvas::new(width, height);
        self.append(canvas.element());
        canvas
    }
}
