//! Charts drawn from a [`DTable`](crate::data::table::DTable): line, area,
//! bar, scatter and histogram. Apps make them with
//! [`Dapp::line_chart`](crate::app::Dapp::line_chart) and its siblings.
//!
//! What this module offers apps directly is how charts write numbers and
//! read dates, for use in your own text and tables: [`format_value`],
//! [`format_compact`], [`parse_date`] and [`parse_date_with`].

// This module is the drawing half: `render` turns a `ChartSpec` and a table
// into an SVG string plus a `Layout` describing where every value ended up.
// It touches no browser API, so it is tested natively. The `Chart`
// component puts the result on the page and adds the legend, hover read-out
// and data table.
//
// The look follows a few fixed rules: thin marks, a recessive hairline
// grid, one y-axis, text in text colours (never in a series colour), and a
// palette of eight colours assigned in a fixed order so a series keeps its
// colour whatever the data is filtered to.
//
// The drawing is spread over a few files: `render` (line, area, bar and
// scatter charts, and histograms), `bars` (stacking, and bars turned on
// their side), `scale` (the value axis), `dates` (time axes and reading
// dates), `histogram` (bins), `series` (one series per value of a column)
// and `format` (numbers and text).

mod bars;
mod dates;
mod format;
mod histogram;
mod render;
mod scale;
mod series;
#[cfg(test)]
mod tests;

pub(crate) use dates::{civil_from_days, days_from_civil, parse_offset, written_offset};
pub use dates::{parse_date, parse_date_with};
pub(crate) use format::escape;
pub(crate) use format::group_thousands;
pub use format::{format_compact, format_value};
#[cfg(test)]
pub(crate) use histogram::histogram_table;
pub(crate) use histogram::histogram_table_named;
#[cfg(test)]
pub(crate) use render::render;
pub(crate) use render::render_prepared;
pub(crate) use series::{Prepared, SeriesColours, prepare};

use crate::components::table::Format;

/// How many series a line or bar chart draws. The palette has eight colours
/// that stay tellable apart (including for colour-blind readers) when they
/// sit next to each other; a ninth would not be.
pub(crate) const MAX_SERIES: usize = 8;
/// How many series a scatter chart draws. In a scatter every colour can end
/// up beside every other, and only the first three stay distinct that way.
pub(crate) const MAX_SCATTER_SERIES: usize = 3;

const FONT_SIZE: f64 = 12.0;
/// Rough width of one character of tick text, to reserve room for labels
/// without measuring them in a browser.
const CHAR_WIDTH: f64 = 6.6;
const MAX_LABEL_CHARS: usize = 18;

/// The kind of chart.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum ChartKind {
    /// Lines, for change along an ordered x (time, steps).
    Line,
    /// Lines with the space down to zero lightly filled, for an amount that
    /// changes along an ordered x. Best with one or two series.
    Area,
    /// Vertical bars, for comparing amounts across categories.
    Bar,
    /// Dots, for the relationship between two numeric columns.
    Scatter,
    /// Bars counting how many rows fall in each range of one numeric
    /// column, to see how its values are spread.
    Histogram,
}

/// What to draw: which columns, and how.
#[derive(Debug, Clone)]
pub(crate) struct ChartSpec {
    /// The kind of chart.
    pub kind: ChartKind,
    /// The column along the x-axis.
    pub x: String,
    /// The columns to plot, one series each.
    pub y: Vec<String>,
    /// Text under the x-axis (empty for none).
    pub x_label: String,
    /// Text above the y-axis (empty for none).
    pub y_label: String,
    /// Height of the drawing in pixels, axis labels included.
    pub height: f64,
    /// Bar charts: stack the series on top of each other instead of placing
    /// them side by side.
    pub stacked: bool,
    /// Histograms: roughly how many bars to aim for; 0 picks a number from
    /// the amount of data. The ranges are rounded to tidy numbers, so the
    /// exact count can differ.
    pub bins: usize,
    /// Bar charts: draw the bars sideways, with the categories down the
    /// left. The right choice for long category names, or many categories.
    pub horizontal: bool,
    /// How dates on x are written, for [`parse_date_with`], when they are
    /// not in a form that is recognised on its own (see [`parse_date`]).
    pub date_format: Option<String>,
    /// The time the date axis is drawn in, as minutes from UTC: its ticks
    /// fall on round hours and days there, and are labelled with its clock.
    /// `None` picks one: the offset every time on x is written with, when
    /// they share one, and UTC otherwise.
    pub time_offset: Option<i32>,
    /// Line, area, bar and scatter charts: the column whose values split
    /// the one `y` column into series, one per value. `None` draws the `y`
    /// columns as they are.
    pub series_by: Option<String>,
    /// With `series_by`: the series in the order to draw them, whether or
    /// not they have rows yet. Series it does not name come after.
    pub series_order: Vec<String>,
    /// Numbers on x on a log scale: line, area and scatter charts, and
    /// histograms (whose ranges are then even on that scale). Rows with x
    /// at or below zero are left out. Dates and categories ignore it.
    pub log_x: bool,
    /// The values on a log scale (the bars' length on sideways bars).
    /// Values at or below zero are left out.
    pub log_y: bool,
    /// How the values are written, on their axis, in the read-out and in
    /// the table view. `None` writes them plainly.
    pub format: Option<Format>,
}

impl ChartSpec {
    /// A spec with the default height and no axis labels.
    pub fn new(kind: ChartKind, x: &str, y: &[&str]) -> Self {
        ChartSpec {
            kind,
            x: x.to_string(),
            y: y.iter().map(|name| name.to_string()).collect(),
            x_label: String::new(),
            y_label: String::new(),
            height: 320.0,
            stacked: false,
            bins: 0,
            horizontal: false,
            date_format: None,
            time_offset: None,
            series_by: None,
            series_order: Vec::new(),
            log_x: false,
            log_y: false,
            format: None,
        }
    }

    /// The most series this kind of chart draws, and so the most colours it
    /// uses.
    pub fn max_series(&self) -> usize {
        match self.kind {
            ChartKind::Scatter => MAX_SCATTER_SERIES,
            // A histogram counts one column: it has no y columns.
            ChartKind::Histogram => 0,
            _ => MAX_SERIES,
        }
    }

    /// The series actually drawn: the `y` columns, up to the limit for this
    /// kind of chart.
    pub fn drawn_series(&self) -> &[String] {
        &self.y[..self.y.len().min(self.max_series())]
    }

    /// Histograms: what the counts are called in the read-out and the table
    /// view. The y label, so they agree with the axis; "rows" without one.
    pub(crate) fn count_name(&self) -> &str {
        match self.y_label.as_str() {
            // The table view already has columns with these names.
            "" | "from" | "to" => "rows",
            label => label,
        }
    }
}

/// One x position in a drawn chart.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct RowLayout {
    /// Horizontal position, in pixels from the left of the drawing.
    pub x: f64,
    /// The x value as text.
    pub label: String,
}

/// One value in a drawn chart.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct PointLayout {
    /// Vertical position of the value, in pixels from the top.
    pub y: f64,
    /// The value itself.
    pub value: f64,
}

/// One series in a drawn chart.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct SeriesLayout {
    /// The column name.
    pub name: String,
    /// Which of the palette's colours it has, from 0.
    pub colour: usize,
    /// One entry per row; `None` where the value is missing.
    pub points: Vec<Option<PointLayout>>,
}

/// Where everything is in a drawn chart, for hit-testing the pointer.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Layout {
    /// The kind of chart.
    pub kind: ChartKind,
    /// Whether the chart is turned on its side (horizontal bars). Then the
    /// categories run top to bottom: a row's `x` is its *vertical* position
    /// and a point's `y` is its *horizontal* one.
    pub horizontal: bool,
    /// The name of the x column.
    pub x_name: String,
    /// Left edge of the plot area.
    pub left: f64,
    /// Right edge of the plot area.
    pub right: f64,
    /// Top edge of the plot area.
    pub top: f64,
    /// Bottom edge of the plot area.
    pub bottom: f64,
    /// Width of one category slot (bar and line charts with text on x).
    pub band: f64,
    /// The x positions, left to right for line and bar charts.
    pub rows: Vec<RowLayout>,
    /// The series, in the order given.
    pub series: Vec<SeriesLayout>,
}

/// A drawn chart.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Plot {
    /// The drawing.
    pub svg: String,
    /// Where things are, or `None` if there was nothing to draw.
    pub layout: Option<Layout>,
    /// Something the reader should know (series left out, bad column).
    pub note: Option<String>,
}
