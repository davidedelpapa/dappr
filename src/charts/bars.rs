//! Bars: stacking, the shape of one bar segment, and bar charts turned on
//! their side.
use super::format::{
    are_years, escape, format_log_tick, format_tick, format_value, left_out_note, on_x, shorten,
    text_width, ticks_in_format,
};
use super::render::{join_notes, message};
use super::scale::{Scale, log_ticks, nice_ticks};
use super::series::Prepared;
use super::{CHAR_WIDTH, ChartKind, FONT_SIZE, Layout, Plot, PointLayout, RowLayout, SeriesLayout};
use crate::data::table::Cell;
use std::fmt::Write;

/// Where each segment of a stacked bar starts and ends, in data units:
/// positive values pile up from zero, negative ones pile down from it.
pub(super) fn stack(values: &[Vec<Option<f64>>], rows: usize) -> Vec<Vec<Option<(f64, f64)>>> {
    let mut up = vec![0.0; rows];
    let mut down = vec![0.0; rows];
    values
        .iter()
        .map(|series| {
            series
                .iter()
                .enumerate()
                .map(|(row, value)| {
                    value.map(|value| {
                        let base = if value >= 0.0 {
                            &mut up[row]
                        } else {
                            &mut down[row]
                        };
                        let from = *base;
                        *base += value;
                        (from, *base)
                    })
                })
                .collect()
        })
        .collect()
}

/// A bar segment from `from` to `to` (both y positions). With `round_end`,
/// the `to` end is rounded: that is the end showing the value. The `from`
/// end -- the baseline, or the segment below in a stack -- stays square.
pub(super) fn bar_path(x: f64, width: f64, from: f64, to: f64, round_end: bool) -> String {
    let height = (from - to).abs();
    let r = if round_end {
        4f64.min(width / 2.0).min(height)
    } else {
        0.0
    };
    // `d` is +1 when the bar goes up from `from`, -1 when down.
    let d = if to <= from { 1.0 } else { -1.0 };
    format!(
        "M{x0:.1},{b:.1}L{x0:.1},{yr:.1}Q{x0:.1},{y:.1} {xr0:.1},{y:.1}L{xr1:.1},{y:.1}Q{x1:.1},{y:.1} {x1:.1},{yr:.1}L{x1:.1},{b:.1}Z",
        x0 = x,
        x1 = x + width,
        xr0 = x + r,
        xr1 = x + width - r,
        b = from,
        y = to,
        yr = to + d * r,
    )
}

/// A sideways bar segment at height `y`, from `from` to `to` (both x
/// positions), `thickness` tall. As in [`bar_path`], only the `to` end may
/// be rounded.
fn horizontal_bar_path(y: f64, thickness: f64, from: f64, to: f64, round_end: bool) -> String {
    let length = (to - from).abs();
    let r = if round_end {
        4f64.min(thickness / 2.0).min(length)
    } else {
        0.0
    };
    // `d` is +1 when the bar goes right from `from`, -1 when left.
    let d = if to >= from { 1.0 } else { -1.0 };
    format!(
        "M{b:.1},{y0:.1}L{xr:.1},{y0:.1}Q{x:.1},{y0:.1} {x:.1},{yr0:.1}L{x:.1},{yr1:.1}Q{x:.1},{y1:.1} {xr:.1},{y1:.1}L{b:.1},{y1:.1}Z",
        b = from,
        x = to,
        xr = to - d * r,
        y0 = y,
        y1 = y + thickness,
        yr0 = y + r,
        yr1 = y + thickness - r,
    )
}

/// A bar chart turned on its side: categories down the left, values along
/// the bottom. Unlike the other charts it grows taller with the number of
/// categories, so every one keeps a readable row.
pub(super) fn render_horizontal_bars(prepared: &Prepared, width: f64) -> Plot {
    let (spec, data) = (&*prepared.spec, &*prepared.data);
    let width = width.max(160.0);
    let Some(category_column) = data.column(&spec.x) else {
        return message(
            width,
            spec.height,
            &format!("No column named \"{}\"", spec.x),
        );
    };
    let drawn = spec.drawn_series();
    if drawn.is_empty() {
        return message(width, spec.height, "No columns to plot");
    }
    for name in drawn {
        if data.column(name).is_none() {
            return message(width, spec.height, &format!("No column named \"{name}\""));
        }
    }
    let note = (drawn.len() < spec.y.len()).then(|| {
        format!(
            "Showing the first {} of {} series",
            drawn.len(),
            spec.y.len()
        )
    });
    let n = data.n_rows();
    if n == 0 {
        return message(width, spec.height, "No data to plot");
    }
    let mut values: Vec<Vec<Option<f64>>> = drawn
        .iter()
        .map(|name| {
            data.column(name)
                .map(|column| {
                    column
                        .cells()
                        .iter()
                        .map(|cell| cell.as_f64().filter(|v| v.is_finite()))
                        .collect()
                })
                .unwrap_or_default()
        })
        .collect();
    // A log scale has no place for zero or below: those values are left out.
    let mut left_out = 0;
    if spec.log_y {
        for value in values.iter_mut().flatten() {
            if value.is_some_and(|v| v <= 0.0) {
                *value = None;
                left_out += 1;
            }
        }
    }
    let note = join_notes(note, left_out_note(left_out));
    let stacked = spec.stacked && drawn.len() > 1;
    let stacks = if stacked {
        stack(&values, n)
    } else {
        Vec::new()
    };
    let extent: Vec<f64> = if stacked {
        stacks
            .iter()
            .flatten()
            .flatten()
            .map(|(_, to)| *to)
            .collect()
    } else {
        values.iter().flatten().flatten().copied().collect()
    };
    if extent.is_empty() {
        let text = if spec.log_y {
            "No numbers above zero for a log scale"
        } else {
            "No numbers to plot"
        };
        return message(width, spec.height, text);
    }

    // ---- Labels down the left, at most 40% of the width ----
    let years = are_years(&category_column.numbers());
    let labels: Vec<String> = category_column
        .cells()
        .iter()
        .map(|cell| match cell {
            Cell::Number(number) => on_x(format_value(*number), years),
            other => other.to_string(),
        })
        .collect();
    let widest = labels
        .iter()
        .map(|label| text_width(&shorten(label)))
        .fold(0.0, f64::max);
    let left = (widest + 14.0).min(width * 0.4);
    let right = (width - 16.0).max(left + 40.0);
    // How many characters of a label fit in the space on the left.
    let fits = (((left - 14.0) / CHAR_WIDTH).floor() as usize).max(3);
    let fit = |label: &str| -> String {
        if label.chars().count() <= fits {
            label.to_string()
        } else {
            let head: String = label.chars().take(fits - 1).collect();
            format!("{head}\u{2026}")
        }
    };

    // ---- Value scale, along the bottom: including zero, or on a log
    // scale, which the bars grow along from its start ----
    let target = (((right - left) / 90.0).floor() as usize).clamp(2, 8);
    let tick_values: Vec<(f64, String)> = if spec.log_y {
        let value_min = extent.iter().copied().fold(f64::INFINITY, f64::min);
        let value_max = extent.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let ticks = log_ticks(value_min, value_max, target);
        let compact = ticks[ticks.len() - 1] >= 10_000.0;
        ticks
            .into_iter()
            .map(|value| (value, format_log_tick(value, compact)))
            .collect()
    } else {
        let value_min = extent.iter().copied().fold(0.0, f64::min);
        let value_max = extent.iter().copied().fold(0.0, f64::max);
        let (first, step, count) = nice_ticks(value_min, value_max, target);
        let last = first + step * (count - 1) as f64;
        let compact = first.abs().max(last.abs()) >= 10_000.0;
        (0..count)
            .map(|i| {
                let value = first + step * i as f64;
                (value, format_tick(value, step, compact))
            })
            .collect()
    };
    let tick_values = ticks_in_format(tick_values, spec);
    let (first, last) = (tick_values[0].0, tick_values[tick_values.len() - 1].0);
    let scale = Scale::new((first, last), (left, right), spec.log_y);

    // ---- Rows: at least as tall as the bars need, and the chart at least
    // as tall as asked ----
    let top = if spec.y_label.is_empty() { 10.0 } else { 28.0 };
    let below = if spec.x_label.is_empty() { 26.0 } else { 46.0 };
    let series_count = drawn.len() as f64;
    let side_by_side = if stacked { 1.0 } else { series_count };
    let smallest_band = side_by_side * 10.0 + 2.0 * (side_by_side - 1.0) + 10.0;
    let band = ((spec.height.max(120.0) - top - below) / n as f64).max(smallest_band);
    let bottom = top + band * n as f64;
    let height = bottom + below;
    let bar_thickness = ((band * 0.8 - 2.0 * (side_by_side - 1.0)) / side_by_side).clamp(1.0, 24.0);
    let group_thickness = bar_thickness * side_by_side + 2.0 * (side_by_side - 1.0);

    let rows: Vec<RowLayout> = labels
        .iter()
        .enumerate()
        .map(|(position, label)| RowLayout {
            x: top + band * (position as f64 + 0.5),
            label: label.clone(),
        })
        .collect();
    let series: Vec<SeriesLayout> = drawn
        .iter()
        .enumerate()
        .map(|(index, name)| SeriesLayout {
            name: name.clone(),
            colour: prepared.colour(index),
            points: values[index]
                .iter()
                .enumerate()
                .map(|(row, value)| {
                    value.map(|value| PointLayout {
                        y: match stacks.get(index).and_then(|s| s[row]) {
                            Some((_, to)) => scale.at(to),
                            None => scale.at(value),
                        },
                        value,
                    })
                })
                .collect(),
        })
        .collect();

    // ---- SVG ----
    let mut svg = String::new();
    let _ = write!(
        svg,
        "<svg xmlns=\"http://www.w3.org/2000/svg\" class=\"dappr-chart-svg\" width=\"{width}\" \
         height=\"{height:.0}\" viewBox=\"0 0 {width} {height:.0}\" role=\"img\" aria-label=\"{}\">",
        escape(&format!(
            "{} chart of {} by {}",
            if stacked { "Stacked bar" } else { "Bar" },
            drawn.join(", "),
            spec.x
        ))
    );
    svg.push_str("<g class=\"dappr-chart-grid\">");
    let ticks: Vec<(f64, String)> = tick_values
        .into_iter()
        .map(|(value, label)| (scale.at(value), label))
        .collect();
    for (x, _) in &ticks {
        let _ = write!(
            svg,
            "<line x1=\"{x:.1}\" x2=\"{x:.1}\" y1=\"{top:.1}\" y2=\"{bottom:.1}\"/>"
        );
    }
    svg.push_str("</g><g class=\"dappr-chart-ticks\">");
    for (x, text) in &ticks {
        let half = text_width(text) / 2.0;
        let (x, anchor) = if x + half > width {
            (x.min(width), "end")
        } else {
            (*x, "middle")
        };
        let _ = write!(
            svg,
            "<text x=\"{x:.1}\" y=\"{:.1}\" text-anchor=\"{anchor}\">{}</text>",
            bottom + 18.0,
            escape(text)
        );
    }
    for row in &rows {
        let _ = write!(
            svg,
            "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\">{}</text>",
            left - 8.0,
            row.x + FONT_SIZE / 3.0,
            escape(&fit(&row.label))
        );
    }
    if !spec.y_label.is_empty() {
        let _ = write!(
            svg,
            "<text class=\"dappr-chart-axis-label\" x=\"0\" y=\"12\">{}</text>",
            escape(&spec.y_label)
        );
    }
    if !spec.x_label.is_empty() {
        let _ = write!(
            svg,
            "<text class=\"dappr-chart-axis-label\" x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\">{}</text>",
            (left + right) / 2.0,
            height - 6.0,
            escape(&spec.x_label)
        );
    }
    svg.push_str("</g>");

    // The highlight behind the hovered row; the component moves and shows it.
    let _ = write!(
        svg,
        "<rect class=\"dappr-chart-band\" visibility=\"hidden\" x=\"{left:.1}\" width=\"{:.1}\" height=\"{band:.1}\"/>",
        right - left
    );

    let zero = scale.at(0.0);
    let outermost = |row: usize, index: usize, rightward: bool| {
        !stacks.iter().skip(index + 1).any(|other| {
            other[row].is_some_and(|(from, to)| (to >= from) == rightward && to != from)
        })
    };
    for (index, series) in series.iter().enumerate() {
        let colour = series.colour;
        let _ = write!(svg, "<g class=\"dappr-chart-bars dappr-s{colour}\">");
        for (position, point) in series.points.iter().enumerate() {
            let Some(point) = point else { continue };
            let path = if stacked {
                let Some((from, to)) = stacks[index][position] else {
                    continue;
                };
                if from == to {
                    continue;
                }
                let rightward = to >= from;
                let (mut x_from, x_to) = (scale.at(from), scale.at(to));
                // A 2px gap separates a segment from the one before it.
                if from != 0.0 && (x_to - x_from).abs() > 3.0 {
                    x_from += if rightward { 2.0 } else { -2.0 };
                }
                horizontal_bar_path(
                    rows[position].x - bar_thickness / 2.0,
                    bar_thickness,
                    x_from,
                    x_to,
                    outermost(position, index, rightward),
                )
            } else {
                if point.value == 0.0 {
                    continue;
                }
                let y =
                    rows[position].x - group_thickness / 2.0 + index as f64 * (bar_thickness + 2.0);
                horizontal_bar_path(y, bar_thickness, zero, point.y, true)
            };
            let _ = write!(svg, "<path d=\"{path}\"/>");
        }
        svg.push_str("</g>");
    }
    // The line the bars grow from, over their square ends.
    let _ = write!(
        svg,
        "<line class=\"dappr-chart-baseline\" x1=\"{zero:.1}\" x2=\"{zero:.1}\" y1=\"{top:.1}\" y2=\"{bottom:.1}\"/>"
    );
    svg.push_str("</svg>");

    Plot {
        svg,
        layout: Some(Layout {
            kind: ChartKind::Bar,
            horizontal: true,
            x_name: spec.x.clone(),
            left,
            right,
            top,
            bottom,
            band,
            rows,
            series,
        }),
        note,
    }
}
