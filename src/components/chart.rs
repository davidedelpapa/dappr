//! ## Chart: a line, area, bar or scatter chart, or a histogram, of a [`DTable`]
//!
//! Like [`Table`], a chart takes a
//! `DTable` for a fixed chart, or a `Signal<DTable>` for one that redraws
//! when the data changes.
//!
//! Around the drawing itself, a chart carries:
//!
//! - a **legend**, when there is more than one series;
//! - a **read-out** that follows the pointer, and the arrow keys when the
//!   chart has keyboard focus;
//! - a **"Show data" table** with the plotted values, so nothing can only
//!   be read by hovering or by telling colours apart.
use crate::charts::{
    ChartKind, ChartSpec, Layout, Prepared, SeriesColours, SeriesLayout, format_value,
    histogram_table_named, prepare, render_prepared,
};
use crate::communication::IntoSignal;
use crate::communication::signals::Signal;
use crate::communication::subscription::Subscription;
use crate::components::table::{Format, Table};
use crate::data::table::{DTable, IntoColumns};
use crate::framework::dom;
use crate::framework::traits::Component;
use std::cell::RefCell;
use std::fmt::Display;
use std::rc::Rc;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::{Element, HtmlElement, KeyboardEvent, MouseEvent, ResizeObserver};

/// Width used until the chart knows how wide its place on the page is.
const FALLBACK_WIDTH: f64 = 640.0;
/// How close (in pixels) the pointer must be to a scatter dot to select it.
const SCATTER_REACH: f64 = 24.0;

struct State {
    spec: ChartSpec,
    data: DTable,
    /// Which colour each series has, kept from one drawing to the next.
    colours: SeriesColours,
    width: f64,
    layout: Option<Layout>,
    /// The selected position: a row for line and bar charts, an index into
    /// [`scatter_points`] for a scatter chart.
    selected: Option<usize>,
}

/// The pieces of the chart that get updated.
#[derive(Clone)]
struct Parts {
    title: HtmlElement,
    legend: HtmlElement,
    plot: HtmlElement,
    drawing: HtmlElement,
    tooltip: HtmlElement,
    note: HtmlElement,
    /// "Show data", closed or open, and the table in it.
    data_view: HtmlElement,
    table: Table,
}

/// A chart on the page.
///
/// # Example
/// ```no_run
/// use dappr::prelude::*;
///
/// #[dappr::main]
/// fn app(dapp: &Dapp) -> Result<(), DataError> {
///     let sales = DTable::from_csv("month,north,south\nJan,120,80\nFeb,150,95")?;
///     dapp.line_chart(&sales, "month", &["north", "south"])
///         .title("Monthly sales")
///         .y_label("Units");
///     Ok(())
/// }
/// ```
#[derive(Clone)]
pub struct Chart {
    el: HtmlElement,
    parts: Parts,
    state: Rc<RefCell<State>>,
    data: Signal<DTable>,
}

fn child(parent: &HtmlElement, tag: &str, class: &str) -> HtmlElement {
    let el = dom::create_element(tag);
    el.set_class_name(class);
    parent.append_child(&el).expect("Failed to build the chart");
    el
}

impl Chart {
    /// A chart of `source`: column `x` along the x-axis, one series per
    /// column in `y`.
    pub(crate) fn new(
        kind: ChartKind,
        source: impl IntoSignal<DTable>,
        x: &str,
        y: impl IntoColumns,
    ) -> Self {
        let data = source.into_signal();
        let y = y.into_columns();
        let y: Vec<&str> = y.iter().map(String::as_str).collect();
        let spec = ChartSpec::new(kind, x, &y);

        let el = dom::create_element("figure");
        el.set_class_name("dappr-chart");
        let title = child(&el, "figcaption", "dappr-chart-title");
        title.set_hidden(true);
        let legend = child(&el, "div", "dappr-chart-legend");
        let plot = child(&el, "div", "dappr-chart-plot");
        // Focusable, so the read-out can be driven with the arrow keys.
        plot.set_tab_index(0);
        let drawing = child(&plot, "div", "dappr-chart-drawing");
        let tooltip = child(&plot, "div", "dappr-chart-tooltip");
        tooltip.set_hidden(true);
        let note = child(&el, "small", "dappr-chart-note");
        note.set_hidden(true);

        // The table view: the same columns, as numbers.
        let details = child(&el, "details", "dappr-chart-data");
        child(&details, "summary", "").set_text_content(Some("Show data"));
        // Filled in by `redraw`, which knows what was plotted.
        let table = Table::new(Signal::new(DTable::new()));
        details
            .append_child(table.element())
            .expect("Failed to build the chart");

        let parts = Parts {
            title,
            legend,
            plot,
            drawing,
            tooltip,
            note,
            data_view: details,
            table,
        };
        let state = Rc::new(RefCell::new(State {
            spec,
            data: data.get(),
            colours: SeriesColours::default(),
            width: FALLBACK_WIDTH,
            layout: None,
            selected: None,
        }));

        redraw(&state, &parts);

        // Redraw when the data changes.
        let (state_in, parts_in) = (Rc::clone(&state), parts.clone());
        dom::bind(
            &el,
            data.subscribe(move |table| {
                state_in.borrow_mut().data = table.clone();
                redraw(&state_in, &parts_in);
            }),
        );

        // Redraw at the right size when the chart's place on the page
        // changes width (including the first time it gets one).
        let (state_in, parts_in, el_in) = (Rc::clone(&state), parts.clone(), el.clone());
        let on_resize = Closure::<dyn FnMut()>::new(move || {
            let width = f64::from(el_in.client_width());
            if width > 0.0 && (width - state_in.borrow().width).abs() >= 1.0 {
                state_in.borrow_mut().width = width;
                redraw(&state_in, &parts_in);
            }
        });
        if let Ok(observer) = ResizeObserver::new(on_resize.as_ref().unchecked_ref()) {
            observer.observe(&el);
            // Stop observing when the chart leaves the page; that also
            // frees `on_resize` and everything it holds.
            dom::bind(
                &el,
                Subscription::new_owning(move || {
                    observer.disconnect();
                    drop(on_resize);
                }),
            );
        }

        // The read-out follows the pointer...
        let (state_in, parts_in) = (Rc::clone(&state), parts.clone());
        let listener = dom::on(&parts.plot, "pointermove", move |event| {
            let Some(event) = event.dyn_ref::<MouseEvent>() else {
                return;
            };
            let bounds = parts_in.drawing.get_bounding_client_rect();
            let x = f64::from(event.client_x()) - bounds.left();
            let y = f64::from(event.client_y()) - bounds.top();
            let target = state_in
                .borrow()
                .layout
                .as_ref()
                .and_then(|layout| nearest(layout, x, y));
            select(&state_in, &parts_in, target);
        });
        dom::bind(&el, listener);
        let (state_in, parts_in) = (Rc::clone(&state), parts.clone());
        let listener = dom::on(&parts.plot, "pointerleave", move |_| {
            select(&state_in, &parts_in, None);
        });
        dom::bind(&el, listener);

        // ...and the arrow keys, when the chart has keyboard focus.
        let (state_in, parts_in) = (Rc::clone(&state), parts.clone());
        let listener = dom::on(&parts.plot, "focus", move |_| {
            let current = state_in.borrow().selected;
            select(&state_in, &parts_in, Some(current.unwrap_or(0)));
        });
        dom::bind(&el, listener);
        let (state_in, parts_in) = (Rc::clone(&state), parts.clone());
        let listener = dom::on(&parts.plot, "blur", move |_| {
            select(&state_in, &parts_in, None);
        });
        dom::bind(&el, listener);
        let (state_in, parts_in) = (Rc::clone(&state), parts.clone());
        let listener = dom::on(&parts.plot, "keydown", move |event| {
            let Some(key_event) = event.dyn_ref::<KeyboardEvent>() else {
                return;
            };
            let (count, current) = {
                let state = state_in.borrow();
                let count = state.layout.as_ref().map_or(0, positions);
                (count, state.selected)
            };
            if count == 0 {
                return;
            }
            let last = count - 1;
            let target = match key_event.key().as_str() {
                "ArrowRight" => Some(current.map_or(0, |i| (i + 1).min(last))),
                "ArrowLeft" => Some(current.map_or(last, |i| i.saturating_sub(1))),
                "Home" => Some(0),
                "End" => Some(last),
                "Escape" => None,
                _ => return,
            };
            event.prevent_default();
            select(&state_in, &parts_in, target);
        });
        dom::bind(&el, listener);

        Chart {
            el,
            parts,
            state,
            data,
        }
    }

    fn update(self, change: impl FnOnce(&mut State)) -> Self {
        change(&mut self.state.borrow_mut());
        redraw(&self.state, &self.parts);
        self
    }

    /// Keeps something in the chart's state up to date with `source`,
    /// drawing the chart again each time. A later call with the same key
    /// takes over.
    fn follow<T: Clone + 'static>(
        self,
        key: &'static str,
        source: Signal<T>,
        change: impl Fn(&mut State, &T) + 'static,
    ) -> Self {
        let (state, parts) = (Rc::clone(&self.state), self.parts.clone());
        dom::follow(&self.el, key, source, move |value| {
            change(&mut state.borrow_mut(), value);
            redraw(&state, &parts);
        });
        self
    }

    /// A title above the chart: fixed text, or a Signal to follow. Chainable.
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// # let sales = DTable::with_columns(&["month", "units"]);
    /// let region = dapp.select("Region", &["North", "South"]);
    /// dapp.line_chart(&sales, "month", &["units"])
    ///     .title(live!("Sales in the {}", region.value()));
    /// ```
    pub fn title(self, title: impl IntoSignal<String>) -> Self {
        let el = self.parts.title.clone();
        dom::follow(&self.el, "title", title.into_signal(), move |title| {
            el.set_hidden(title.is_empty());
            el.set_text_content(Some(title));
        });
        self
    }

    /// Text under the x-axis: fixed, or a Signal to follow. Chainable.
    pub fn x_label(self, label: impl IntoSignal<String>) -> Self {
        self.follow("x-label", label.into_signal(), |state, label| {
            state.spec.x_label = label.clone()
        })
    }

    /// Text above the y-axis, typically the unit. Chainable. On a histogram
    /// it also names the counts, in the read-out and the table view.
    pub fn y_label(self, label: impl IntoSignal<String>) -> Self {
        self.follow("y-label", label.into_signal(), |state, label| {
            state.spec.y_label = label.clone()
        })
    }

    /// Height of the drawing in pixels (default 320). The width always
    /// follows the chart's place on the page. Chainable.
    pub fn height(self, height: u32) -> Self {
        self.update(|state| state.spec.height = f64::from(height))
    }

    /// Bar charts: stacks the series on top of each other instead of
    /// placing them side by side. Use it when the series are parts of a
    /// whole and the total matters. Chainable.
    pub fn stacked(self) -> Self {
        self.update(|state| state.spec.stacked = true)
    }

    /// Bar charts: draws the bars sideways, with the categories listed
    /// down the left. Use it when the category names are long or there are
    /// many of them; the chart grows taller to give each one a row.
    /// Combines with [`stacked`](Chart::stacked). Chainable.
    pub fn horizontal(self) -> Self {
        self.update(|state| state.spec.horizontal = true)
    }

    /// Says how the dates on the x-axis are written, when they are in a
    /// form that could be read two ways or is not recognised on its own.
    /// In the format, `%d` is the day, `%m` the month as a number, `%b` its
    /// name, `%Y` the year (`%y` for two digits), and `%H` `%M` `%S` the
    /// time; everything else must match as written. Chainable.
    ///
    /// ```ignore
    /// // 03/05/2026 is the 5th of March here, not the 3rd of May.
    /// dapp.line_chart(&data, "date", "visits").date_format("%m/%d/%Y");
    /// ```
    pub fn date_format(self, format: &str) -> Self {
        self.update(|state| state.spec.date_format = Some(format.to_string()))
    }

    /// Draws the date axis in UTC: its ticks fall on round hours and days
    /// in UTC, and are labelled with UTC times. By default the axis is drawn
    /// in the offset all the times on x are written with, and in UTC only
    /// when they differ. The read-out shows each time as written either way.
    /// Chainable.
    pub fn time_in_utc(self) -> Self {
        self.update(|state| state.spec.time_offset = Some(0))
    }

    /// Draws the date axis in a fixed offset from UTC, written as in the
    /// data: `"+05:30"`, `"-0500"`, `"Z"`. Use it to show times logged in
    /// several zones on the clock of one of them. Chainable.
    ///
    /// ```ignore
    /// dapp.line_chart(&data, "time", "load").time_offset("+01:00");
    /// ```
    ///
    /// # Panics
    ///
    /// If `offset` is not written as above.
    pub fn time_offset(self, offset: &str) -> Self {
        let minutes = crate::charts::parse_offset(offset).unwrap_or_else(|| {
            panic!("time_offset: \"{offset}\" is not an offset such as \"+01:00\" or \"-0500\"")
        });
        self.update(|state| state.spec.time_offset = Some(minutes))
    }

    /// Histograms: roughly how many bars to draw. The ranges are rounded to
    /// tidy numbers, so the exact count can differ. Chainable.
    pub fn bins(self, bins: usize) -> Self {
        self.update(|state| state.spec.bins = bins)
    }

    /// Puts the values on a log scale: each step up the axis is ten times
    /// the one below (1, 10, 100, 1K), so values from tens to millions all
    /// stay readable. On sideways bars, the bars' length. Chainable.
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// # let downloads = DTable::new();
    /// dapp.line_chart(&downloads, "date", "downloads")
    ///     .series_by("crate")
    ///     .log_y();
    /// ```
    ///
    /// A log scale has no place for zero or below: such values are left
    /// out, and a note under the chart says how many. Bars and areas grow
    /// from the bottom of the axis, since there is no zero to grow from.
    /// Stacked bars still stack, but a segment's height then shows a ratio,
    /// not a share of the total.
    pub fn log_y(self) -> Self {
        self.update(|state| state.spec.log_y = true)
    }

    /// Puts numbers on x on a log scale: line, area and scatter charts, and
    /// histograms, whose ranges are then even on that scale (1–10, 10–100,
    /// or finer), which suits values spread over many powers of ten.
    /// Chainable.
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// # let crates = DTable::new();
    /// // How many crates have 10, 100, 1,000... downloads.
    /// dapp.histogram(&crates, "downloads").log_x();
    /// ```
    ///
    /// Rows with x at or below zero are left out, and a note says how
    /// many. Dates, and the categories of a bar chart, are not numbers to
    /// scale, and ignore it.
    pub fn log_x(self) -> Self {
        self.update(|state| state.spec.log_x = true)
    }

    /// One series per value of `column`, for data with a row per x and
    /// series: a table of dates, crates and downloads gives one line per
    /// crate. Give the chart one `y` column, the values to split. Line,
    /// area, bar and scatter charts. Chainable.
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// let downloads = DTable::from_csv(
    ///     "date,crate,downloads\n\
    ///      2026-03-01,serde,410\n2026-03-01,tokio,250\n\
    ///      2026-03-02,serde,430\n2026-03-02,tokio,270",
    /// )
    /// .unwrap();
    /// dapp.line_chart(&downloads, "date", "downloads")
    ///     .series_by("crate")
    ///     .title("Downloads per day");
    /// ```
    ///
    /// - The series come in the order their values first appear in the
    ///   data, and take their colours in that order. When the data changes,
    ///   a series that is still there keeps its colour, and a new one takes
    ///   the first that is free.
    /// - Rows with the same x and the same series are added together. On a
    ///   scatter chart, each row stays a dot of its own.
    /// - Numbers and dates on x are put in order.
    /// - A line passes over an x where its series has no row, and breaks
    ///   where a row's value is missing.
    /// - Rows with no value in `column` are left out.
    ///
    /// To compare series picked while the app runs, chart a
    /// `Signal<DTable>` filtered to them: the chart follows the filter. When
    /// each one's rows arrive on their own, say which are coming with
    /// [`series_order`](Chart::series_order).
    pub fn series_by(self, column: &str) -> Self {
        self.update(|state| state.spec.series_by = Some(column.to_string()))
    }

    /// The series in the order you give, in place of the order the data has
    /// them: a fixed list, or a Signal to follow. With
    /// [`series_by`](Chart::series_by). Chainable.
    ///
    /// Each name has its colour from the start, rows or not. So when every
    /// series is fetched on its own, the colours are the same on each visit,
    /// whichever answer comes first:
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// # let downloads = Signal::new(DTable::new());
    /// let picked = dapp
    ///     .multiselect("Compare", &["serde", "tokio", "rand"])
    ///     .value();
    /// // `downloads` gets the rows of each crate as they arrive.
    /// dapp.line_chart(&downloads, "date", "downloads")
    ///     .series_by("crate")
    ///     .series_order(&picked);
    /// ```
    ///
    /// Names without rows are not drawn, and not in the legend. Series that
    /// the list does not name come after the others.
    pub fn series_order<S: Display + Clone + 'static>(
        self,
        names: impl IntoSignal<Vec<S>>,
    ) -> Self {
        self.follow("series-order", names.into_signal(), |state, names| {
            state.spec.series_order = names.iter().map(ToString::to_string).collect();
        })
    }

    /// Writes the chart's values in a [`Format`]: on their axis, in the
    /// read-out and under "Show data". Without one, the read-out and the
    /// table give the numbers in full. Chainable.
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// # let growth = DTable::new();
    /// // 0.048 is 4.8%.
    /// dapp.line_chart(&growth, "week", "growth").format(Format::Percent(1));
    /// ```
    ///
    /// The axis has round numbers, so it writes no more decimals than they
    /// need (`5%`), and shortens large ones on its own (`40M`) whatever the
    /// format. What is on x is not a value and keeps its own look.
    pub fn format(self, format: Format) -> Self {
        self.update(|state| state.spec.format = Some(format))
    }

    /// Whether the chart has a "Show data" table under it. It does unless
    /// you turn it off. Chainable.
    ///
    /// The table is there so that every value can be read without hovering
    /// over the chart or telling its colours apart, by people and by screen
    /// readers. Turn it off only where the page shows the same values some
    /// other way, such as in a table of your own next to the chart:
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// # let weekly = DTable::new();
    /// dapp.area_chart(&weekly, "week", "downloads").show_data(false);
    /// dapp.table(&weekly).format("growth", Format::Percent(1));
    /// ```
    pub fn show_data(self, show: bool) -> Self {
        self.parts.data_view.set_hidden(!show);
        self.update(|_| {}) // fills in the table, if it is back
    }

    /// The data being charted. Set it to change what the chart shows.
    pub fn data(&self) -> Signal<DTable> {
        self.data.clone()
    }
}

crate::framework::traits::debug_as_component!(Chart);

impl Component for Chart {
    fn element(&self) -> &HtmlElement {
        &self.el
    }
}

/// How many positions the read-out can be on.
fn positions(layout: &Layout) -> usize {
    match layout.kind {
        ChartKind::Scatter => scatter_points(layout).len(),
        _ => layout.rows.len(),
    }
}

/// A scatter chart's dots as (row, series), left to right.
fn scatter_points(layout: &Layout) -> Vec<(usize, usize)> {
    let mut points: Vec<(usize, usize)> = Vec::new();
    for (series_index, series) in layout.series.iter().enumerate() {
        for (row, point) in series.points.iter().enumerate() {
            if point.is_some() {
                points.push((row, series_index));
            }
        }
    }
    points.sort_by(|a, b| {
        layout.rows[a.0]
            .x
            .partial_cmp(&layout.rows[b.0].x)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    points
}

/// The position the pointer at (`x`, `y`) refers to. On line and bar charts
/// that is the nearest x position, wherever the pointer is vertically, so
/// nobody has to aim at a thin line. On a scatter chart it is the nearest
/// dot within reach.
fn nearest(layout: &Layout, x: f64, y: f64) -> Option<usize> {
    let closest = |candidates: Vec<(usize, f64)>| {
        candidates
            .into_iter()
            .min_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
    };
    match layout.kind {
        ChartKind::Scatter => {
            let distances = scatter_points(layout)
                .into_iter()
                .enumerate()
                .filter_map(|(index, (row, series))| {
                    let point = layout.series[series].points[row]?;
                    let distance =
                        ((layout.rows[row].x - x).powi(2) + (point.y - y).powi(2)).sqrt();
                    Some((index, distance))
                })
                .collect();
            closest(distances)
                .filter(|(_, distance)| *distance <= SCATTER_REACH)
                .map(|(index, _)| index)
        }
        _ => {
            // Sideways bars: the rows run down the page, so it is the
            // pointer's height that picks one.
            let along = if layout.horizontal {
                if y < layout.top || y > layout.bottom {
                    return None;
                }
                y
            } else {
                if x < layout.left - layout.band || x > layout.right + layout.band {
                    return None;
                }
                x
            };
            let distances = layout
                .rows
                .iter()
                .enumerate()
                .map(|(index, row)| (index, (row.x - along).abs()))
                .collect();
            closest(distances).map(|(index, _)| index)
        }
    }
}

fn set(el: &Element, name: &str, value: &str) {
    let _ = el.set_attribute(name, value);
}

/// The class of a series' key, in the legend and the read-out: it mirrors
/// the mark, a stroke for lines, a dot for scatter charts, a block for the
/// rest.
fn swatch(kind: ChartKind) -> &'static str {
    match kind {
        ChartKind::Line => "dappr-chart-swatch-line",
        ChartKind::Scatter => "dappr-chart-swatch-dot",
        _ => "dappr-chart-swatch-bar",
    }
}

/// One line of the read-out: a colour key, the value, and what it is.
fn tooltip_row(tooltip: &HtmlElement, kind: ChartKind, series: &SeriesLayout, value: &str) {
    let row = child(tooltip, "div", "dappr-chart-tooltip-row");
    child(
        &row,
        "span",
        &format!("{} dappr-s{}", swatch(kind), series.colour),
    );
    child(&row, "strong", "").set_text_content(Some(value));
    child(&row, "span", "dappr-chart-tooltip-name").set_text_content(Some(&series.name));
}

/// Moves the read-out to `target` (or hides it), and remembers the choice.
fn select(state: &Rc<RefCell<State>>, parts: &Parts, target: Option<usize>) {
    let mut state = state.borrow_mut();
    let Some(layout) = state.layout.clone() else {
        return;
    };
    let format = state.spec.format.clone();
    let value_text = |value: f64| match &format {
        Some(format) => format.apply(value),
        None => format_value(value),
    };
    let target = target.filter(|index| *index < positions(&layout));
    // Leaving with the pointer keeps the last position for the keyboard.
    if target.is_some() {
        state.selected = target;
    }
    drop(state);

    let find = |selector: &str| parts.drawing.query_selector(selector).ok().flatten();
    let hover_dots = parts
        .drawing
        .query_selector_all(".dappr-chart-hover")
        .expect("valid selector");
    let hide_dots = || {
        for i in 0..hover_dots.length() {
            if let Some(dot) = hover_dots
                .item(i)
                .and_then(|n| n.dyn_into::<Element>().ok())
            {
                set(&dot, "visibility", "hidden");
            }
        }
    };

    let Some(index) = target else {
        parts.tooltip.set_hidden(true);
        hide_dots();
        for selector in [".dappr-chart-crosshair", ".dappr-chart-band"] {
            if let Some(el) = find(selector) {
                set(&el, "visibility", "hidden");
            }
        }
        return;
    };

    // Everything put in the read-out comes from the data, so it goes in as
    // text, never as markup.
    parts.tooltip.set_text_content(None);
    let anchor_x;
    let mut anchor_y = layout.top;
    match layout.kind {
        ChartKind::Scatter => {
            let (row, series_index) = scatter_points(&layout)[index];
            let Some(point) = layout.series[series_index].points[row] else {
                return;
            };
            hide_dots();
            if let Some(dot) = hover_dots
                .item(series_index as u32)
                .and_then(|n| n.dyn_into::<Element>().ok())
            {
                set(&dot, "cx", &format!("{:.1}", layout.rows[row].x));
                set(&dot, "cy", &format!("{:.1}", point.y));
                set(&dot, "visibility", "visible");
            }
            // A dot has two values; say which one this is.
            child(&parts.tooltip, "div", "dappr-chart-tooltip-title").set_text_content(Some(
                &format!("{}: {}", layout.x_name, layout.rows[row].label),
            ));
            tooltip_row(
                &parts.tooltip,
                layout.kind,
                &layout.series[series_index],
                &value_text(point.value),
            );
            anchor_x = layout.rows[row].x;
            anchor_y = (point.y - 12.0).max(layout.top);
        }
        kind => {
            let row = &layout.rows[index];
            if matches!(kind, ChartKind::Line | ChartKind::Area) {
                if let Some(crosshair) = find(".dappr-chart-crosshair") {
                    set(&crosshair, "x1", &format!("{:.1}", row.x));
                    set(&crosshair, "x2", &format!("{:.1}", row.x));
                    set(&crosshair, "visibility", "visible");
                }
            } else if let Some(band) = find(".dappr-chart-band") {
                let attribute = if layout.horizontal { "y" } else { "x" };
                set(
                    &band,
                    attribute,
                    &format!("{:.1}", row.x - layout.band / 2.0),
                );
                set(&band, "visibility", "visible");
            }
            child(&parts.tooltip, "div", "dappr-chart-tooltip-title")
                .set_text_content(Some(&row.label));
            for (series_index, series) in layout.series.iter().enumerate() {
                let point = series.points[index];
                if let Some(dot) = hover_dots
                    .item(series_index as u32)
                    .and_then(|n| n.dyn_into::<Element>().ok())
                {
                    match point {
                        Some(point) => {
                            set(&dot, "cx", &format!("{:.1}", row.x));
                            set(&dot, "cy", &format!("{:.1}", point.y));
                            set(&dot, "visibility", "visible");
                        }
                        None => set(&dot, "visibility", "hidden"),
                    }
                }
                let value = point.map_or("\u{2013}".to_string(), |p| value_text(p.value));
                tooltip_row(&parts.tooltip, kind, series, &value);
            }
            if layout.horizontal {
                // Beside the end of the row's longest bar, level with the row.
                anchor_x = layout
                    .series
                    .iter()
                    .filter_map(|series| series.points[index])
                    .map(|point| point.y)
                    .fold(layout.left, f64::max);
                anchor_y = (row.x - layout.band / 2.0).max(0.0);
            } else {
                anchor_x = row.x;
            }
        }
    }

    // Beside the position, on whichever side has more room.
    let style = parts.tooltip.style();
    let on_left = anchor_x > (layout.left + layout.right) / 2.0;
    let _ = style.set_property("top", &format!("{anchor_y:.0}px"));
    let _ = style.set_property("left", &format!("{anchor_x:.0}px"));
    let _ = style.set_property(
        "transform",
        if on_left {
            "translateX(calc(-100% - 12px))"
        } else {
            "translateX(12px)"
        },
    );
    parts.tooltip.set_hidden(false);
}

/// Fills in "Show data": what was plotted, as numbers.
fn fill_table(state: &State, prepared: &Result<Prepared, String>, table: &Table) {
    let format = state.spec.format.as_ref();
    let data = match state.spec.kind {
        ChartKind::Histogram => {
            let count = state.spec.count_name();
            table.set_formats(&[count], format);
            histogram_table_named(
                &state.data,
                &state.spec.x,
                state.spec.bins,
                count,
                state.spec.log_x,
            )
            .unwrap_or_default()
        }
        _ => {
            let (spec, data) = match prepared {
                Ok(prepared) => (&*prepared.spec, &*prepared.data),
                Err(_) => (&state.spec, &state.data),
            };
            let x = spec.x.as_str();
            let series: Vec<&str> = spec.drawn_series().iter().map(String::as_str).collect();
            // A column drawn against itself is written as x is.
            let values: Vec<&str> = series.iter().copied().filter(|name| *name != x).collect();
            table.set_formats(&values, format);
            data.select([&[x], series.as_slice()].concat())
        }
    };
    table.data().set(data);
}

/// Draws the chart from the current state.
fn redraw(state: &Rc<RefCell<State>>, parts: &Parts) {
    let selected = {
        let mut guard = state.borrow_mut();
        let state = &mut *guard;
        // The series the chart draws: the `y` columns, or one per value of
        // the `series_by` column.
        let mut prepared = prepare(&state.spec, &state.data);
        if let Ok(prepared) = &mut prepared {
            let order: &[String] = match state.spec.series_by {
                Some(_) => &state.spec.series_order,
                None => &[],
            };
            prepared.colours = state.colours.of(&prepared.spec, order);
        }
        let plot = render_prepared(&state.spec, &prepared, state.width);
        // Our own SVG, with every piece of data text escaped by `render`.
        parts.drawing.set_inner_html(&plot.svg);
        state.layout = plot.layout;

        parts.note.set_hidden(plot.note.is_none());
        parts.note.set_text_content(plot.note.as_deref());

        if !parts.data_view.hidden() {
            fill_table(state, &prepared, &parts.table);
        }

        // A legend names the series when there are several. With one, the
        // title already says what is plotted.
        parts.legend.set_text_content(None);
        let series = match &prepared {
            Ok(prepared) => prepared.spec.drawn_series(),
            Err(_) => state.spec.drawn_series(),
        };
        parts.legend.set_hidden(series.len() < 2);
        if series.len() >= 2 {
            let swatch = swatch(state.spec.kind);
            for (index, name) in series.iter().enumerate() {
                let item = child(&parts.legend, "span", "dappr-chart-legend-item");
                let colour = prepared.as_ref().map_or(index, |p| p.colour(index));
                child(&item, "span", &format!("{swatch} dappr-s{colour}"));
                child(&item, "span", "").set_text_content(Some(name));
            }
        }
        // Keep the read-out where it was only if it is currently showing.
        state.selected.filter(|_| !parts.tooltip.hidden())
    };
    parts.tooltip.set_hidden(true);
    if selected.is_some() {
        select(state, parts, selected);
    }
}
