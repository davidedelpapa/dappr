//! Drawing: [`render`], and the message drawn when there is nothing to draw.
use super::bars::{bar_path, render_horizontal_bars, stack};
use super::dates::{parse_date, parse_date_with, time_ticks, written_offset};
use super::format::{escape, format_tick, format_value, shorten, text_width};
use super::histogram::bins_of;
use super::scale::{nice_ticks, padded, whole_ticks, Scale};
use super::series::{prepare, Prepared};
use super::{ChartKind, ChartSpec, Layout, Plot, PointLayout, RowLayout, SeriesLayout, FONT_SIZE};
use crate::data::table::{Cell, DTable};
use std::fmt::Write;

pub(super) fn message(width: f64, height: f64, text: &str) -> Plot {
    let svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" class=\"dappr-chart-svg\" width=\"{width}\" \
         height=\"{height}\" viewBox=\"0 0 {width} {height}\" role=\"img\" aria-label=\"{label}\">\
         <text class=\"dappr-chart-message\" x=\"{cx}\" y=\"{cy}\" text-anchor=\"middle\">{label}</text></svg>",
        label = escape(text),
        cx = width / 2.0,
        cy = height / 2.0,
    );
    Plot {
        svg,
        layout: None,
        note: None,
    }
}

/// Draws `data` as `spec` describes, `width` pixels wide.
pub fn render(spec: &ChartSpec, data: &DTable, width: f64) -> Plot {
    render_prepared(spec, &prepare(spec, data), width)
}

/// Draws what [`prepare`] made of `spec` and its data.
pub(crate) fn render_prepared(
    spec: &ChartSpec,
    prepared: &Result<Prepared, String>,
    width: f64,
) -> Plot {
    match prepared {
        Ok(prepared) => draw(&prepared.spec, &prepared.data, &prepared.absent, width),
        Err(text) => message(width.max(160.0), spec.height.max(120.0), text),
    }
}

/// Draws `data` as `spec` describes. `absent` marks, per series and row,
/// where a split series has no row at all (see [`Prepared`]).
fn draw(spec: &ChartSpec, data: &DTable, absent: &[Vec<bool>], width: f64) -> Plot {
    let width = width.max(160.0);
    let height = spec.height.max(120.0);
    let kind = spec.kind;

    let Some(x_column) = data.column(&spec.x) else {
        return message(width, height, &format!("No column named \"{}\"", spec.x));
    };

    if kind == ChartKind::Bar && spec.horizontal {
        return render_horizontal_bars(spec, data, width);
    }

    // ---- What goes on each axis ----
    // A histogram is drawn from its counts; everything else from the table.
    let histogram = if kind == ChartKind::Histogram {
        let values: Vec<f64> = x_column
            .numbers()
            .into_iter()
            .filter(|v| v.is_finite())
            .collect();
        if values.is_empty() {
            return message(
                width,
                height,
                &format!("A histogram needs numbers in \"{}\"", spec.x),
            );
        }
        Some(bins_of(&values, spec.bins))
    } else {
        None
    };

    let drawn: Vec<String> = match &histogram {
        Some(_) => vec![spec.count_name().to_string()],
        None => spec.drawn_series().to_vec(),
    };
    if drawn.is_empty() {
        return message(width, height, "No columns to plot");
    }
    if histogram.is_none() {
        for name in &drawn {
            if data.column(name).is_none() {
                return message(width, height, &format!("No column named \"{name}\""));
            }
        }
    }
    let mut note = (histogram.is_none() && drawn.len() < spec.y.len()).then(|| {
        format!(
            "Showing the first {} of {} series",
            drawn.len(),
            spec.y.len()
        )
    });

    let read_date = |text: &str| match &spec.date_format {
        Some(format) => parse_date_with(text, format),
        None => parse_date(text),
    };
    // x as numbers, when it can be placed on a number line: numbers as they
    // are, dates as days. (A bar chart never does this: its x is categories.)
    let numeric_x = x_column.is_numeric();
    let cells = x_column.cells();
    let date_x = !numeric_x
        && cells.iter().any(|cell| !cell.is_null())
        && cells.iter().all(|cell| match cell {
            Cell::Null => true,
            Cell::Text(text) => read_date(text).is_some(),
            _ => false,
        });
    if kind == ChartKind::Scatter && !numeric_x && !date_x {
        return message(
            width,
            height,
            &format!("A scatter chart needs numbers or dates in \"{}\"", spec.x),
        );
    }
    let linear_x = histogram.is_some() || ((numeric_x || date_x) && kind != ChartKind::Bar);
    let x_number = |index: usize| -> Option<f64> {
        match &cells[index] {
            Cell::Number(number) => Some(*number).filter(|n| n.is_finite()),
            Cell::Text(text) if date_x => read_date(text),
            _ => None,
        }
    };

    // The rows to draw: one per range for a histogram; otherwise the
    // table's rows, minus those without an x value when x is a number line.
    let row_indices: Vec<usize> = match &histogram {
        Some(bins) => (0..bins.counts.len()).collect(),
        None => (0..data.n_rows())
            .filter(|&i| !linear_x || x_number(i).is_some())
            .collect(),
    };
    if row_indices.is_empty() {
        return message(width, height, "No data to plot");
    }

    // Values per series, aligned with `row_indices`.
    let values: Vec<Vec<Option<f64>>> = match &histogram {
        Some(bins) => vec![bins.counts.iter().map(|c| Some(*c as f64)).collect()],
        None => drawn
            .iter()
            .map(|name| {
                let cells = data.column(name).map(|c| c.cells()).unwrap_or(&[]);
                row_indices
                    .iter()
                    .map(|&i| cells[i].as_f64().filter(|v| v.is_finite()))
                    .collect()
            })
            .collect(),
    };
    let all_values: Vec<f64> = values.iter().flatten().flatten().copied().collect();
    if all_values.is_empty() {
        return message(width, height, "No numbers to plot");
    }

    // Stacked bars: where each segment starts and ends, in data units.
    // Positive values pile upwards from zero, negative ones downwards.
    let stacked = kind == ChartKind::Bar && spec.stacked && drawn.len() > 1;
    let n = row_indices.len();
    let stacks = if stacked {
        stack(&values, n)
    } else {
        Vec::new()
    };

    // ---- y scale ----
    let extent: Vec<f64> = if stacked {
        stacks
            .iter()
            .flatten()
            .flatten()
            .map(|(_, to)| *to)
            .collect()
    } else {
        all_values
    };
    let mut y_min = extent.iter().copied().fold(f64::INFINITY, f64::min);
    let mut y_max = extent.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    if kind != ChartKind::Line && kind != ChartKind::Scatter {
        // Bars and areas are read by how far they reach from zero, so zero
        // must be on the axis.
        y_min = y_min.min(0.0);
        y_max = y_max.max(0.0);
    }
    if kind == ChartKind::Scatter {
        // The axis ends on a round tick, and a round extreme would be that
        // tick: its dot would sit on the edge, cut in half. A little room past
        // the extremes moves the axis on to the next tick.
        (y_min, y_max) = padded(y_min, y_max, 0.03);
    }
    let (y_first, y_step, y_count) = if histogram.is_some() {
        // Counts are whole numbers: no tick at 2.5 rows.
        whole_ticks(y_min, y_max, 5)
    } else {
        nice_ticks(y_min, y_max, 5)
    };
    let y_last = y_first + y_step * (y_count - 1) as f64;
    let compact = y_first.abs().max(y_last.abs()) >= 10_000.0;
    let y_ticks: Vec<(f64, String)> = (0..y_count)
        .map(|i| {
            let value = y_first + y_step * i as f64;
            (value, format_tick(value, y_step, compact))
        })
        .collect();

    // ---- margins ----
    let tick_width = y_ticks
        .iter()
        .map(|(_, label)| text_width(label))
        .fold(0.0, f64::max);
    let left = tick_width + 14.0;
    let top = if spec.y_label.is_empty() { 10.0 } else { 28.0 };
    let bottom = height - if spec.x_label.is_empty() { 26.0 } else { 46.0 };

    // Line charts name each line at its right end when there are few
    // enough lines for that to stay readable.
    let end_labels = kind == ChartKind::Line && (2..=4).contains(&drawn.len());
    let end_label_width = if end_labels {
        drawn
            .iter()
            .map(|name| text_width(&shorten(name)))
            .fold(0.0, f64::max)
            + 12.0
    } else {
        0.0
    };
    // Never let labels squeeze the plot to less than half the drawing.
    let mut right = width - 12.0 - end_label_width;
    let end_labels = end_labels && right - left >= width / 2.0;
    if !end_labels {
        right = width - 12.0;
    }
    let right = right.max(left + 40.0);

    let y_scale = Scale {
        domain: (y_first, y_last),
        range: (bottom, top),
    };

    // ---- x positions ----
    let mut band = (right - left) / n as f64;
    let x_values: Vec<f64> = match &histogram {
        // The middle of each range.
        Some(bins) => (0..n)
            .map(|i| bins.first + bins.step * (i as f64 + 0.5))
            .collect(),
        None => row_indices
            .iter()
            .map(|&i| x_number(i).unwrap_or(0.0))
            .collect(),
    };
    let (x_scale, linear_ticks) = if linear_x {
        let (x_min, x_max) = match &histogram {
            Some(bins) => (bins.first, bins.first + bins.step * n as f64),
            None => (
                x_values.iter().copied().fold(f64::INFINITY, f64::min),
                x_values.iter().copied().fold(f64::NEG_INFINITY, f64::max),
            ),
        };
        let pad = match kind {
            ChartKind::Scatter => 8.0,
            ChartKind::Histogram => 0.0,
            _ => 4.0,
        };
        let scale = Scale {
            domain: (x_min, x_max),
            range: (left + pad, right - pad),
        };
        let target = (((right - left) / 90.0).floor() as usize).clamp(2, 10);
        let ticks: Vec<(f64, String)> = if let Some(bins) = &histogram {
            // A tick on the edges between bars, as many as fit.
            band = (right - left) / n as f64;
            let compact_x = x_min.abs().max(x_max.abs()) >= 1_000_000.0;
            let labels: Vec<String> = (0..=n)
                .map(|i| format_tick(bins.first + bins.step * i as f64, bins.step, compact_x))
                .collect();
            let widest = labels.iter().map(|l| text_width(l)).fold(0.0, f64::max);
            let every = (((widest + 14.0) / band).ceil() as usize).max(1);
            labels
                .into_iter()
                .enumerate()
                .step_by(every)
                .map(|(i, label)| (scale.at(bins.first + bins.step * i as f64), label))
                .collect()
        } else if date_x {
            // The offset the times share, if they do. (`parse_date_with`
            // reads no offsets: its times are UTC.)
            let offset = spec.time_offset.unwrap_or_else(|| {
                let mut offsets = cells.iter().filter_map(|cell| match cell {
                    Cell::Text(text) if spec.date_format.is_none() => Some(written_offset(text)),
                    _ => None,
                });
                let first = offsets.next().unwrap_or(0);
                if offsets.all(|offset| offset == first) {
                    first
                } else {
                    0
                }
            });
            time_ticks(x_min, x_max, target, offset)
                .into_iter()
                .map(|(value, label)| (scale.at(value), label))
                .collect()
        } else {
            let (first, step, count) = nice_ticks(x_min, x_max, target);
            let compact_x = x_min.abs().max(x_max.abs()) >= 1_000_000.0;
            (0..count)
                .map(|i| first + step * i as f64)
                .filter(|v| *v >= x_min - step * 1e-9 && *v <= x_max + step * 1e-9)
                .map(|v| (scale.at(v), format_tick(v, step, compact_x)))
                .collect()
        };
        (Some(scale), ticks)
    } else {
        (None, Vec::new())
    };
    let rows: Vec<RowLayout> = row_indices
        .iter()
        .enumerate()
        .map(|(position, &i)| {
            let x = match &x_scale {
                Some(scale) => scale.at(x_values[position]),
                None => left + band * (position as f64 + 0.5),
            };
            let label = match &histogram {
                Some(bins) => {
                    let from = bins.first + bins.step * position as f64;
                    format!(
                        "{} \u{2013} {}",
                        format_value(from),
                        format_value(from + bins.step)
                    )
                }
                None => match &cells[i] {
                    Cell::Number(number) => format_value(*number),
                    other => other.to_string(),
                },
            };
            RowLayout { x, label }
        })
        .collect();
    // Category labels: show every k-th so they never run into each other.
    let x_ticks: Vec<(f64, String)> = if linear_x {
        linear_ticks
    } else {
        let widest = rows
            .iter()
            .map(|row| text_width(&shorten(&row.label)))
            .fold(0.0, f64::max);
        let every = (((widest + 14.0) / band).ceil() as usize).max(1);
        rows.iter()
            .step_by(every)
            .map(|row| (row.x, shorten(&row.label)))
            .collect()
    };

    let series: Vec<SeriesLayout> = drawn
        .iter()
        .enumerate()
        .map(|(index, name)| SeriesLayout {
            name: name.clone(),
            points: values[index]
                .iter()
                .enumerate()
                .map(|(row, value)| {
                    value.map(|value| PointLayout {
                        // In a stack, the point is the top of the segment.
                        y: match stacks.get(index).and_then(|s| s[row]) {
                            Some((_, to)) => y_scale.at(to),
                            None => y_scale.at(value),
                        },
                        value,
                    })
                })
                .collect(),
        })
        .collect();

    // ---- SVG ----
    let mut svg = String::new();
    let label = match kind {
        ChartKind::Histogram => format!("Histogram of {}", spec.x),
        _ => format!(
            "{} chart of {} by {}",
            match kind {
                ChartKind::Line => "Line",
                ChartKind::Area => "Area",
                ChartKind::Bar if stacked => "Stacked bar",
                ChartKind::Bar => "Bar",
                _ => "Scatter",
            },
            drawn.join(", "),
            spec.x
        ),
    };
    let _ = write!(
        svg,
        "<svg xmlns=\"http://www.w3.org/2000/svg\" class=\"dappr-chart-svg\" width=\"{width}\" \
         height=\"{height}\" viewBox=\"0 0 {width} {height}\" role=\"img\" aria-label=\"{}\">",
        escape(&label)
    );

    // Grid and y ticks.
    svg.push_str("<g class=\"dappr-chart-grid\">");
    for (value, _) in &y_ticks {
        let y = y_scale.at(*value);
        let _ = write!(
            svg,
            "<line x1=\"{left:.1}\" x2=\"{right:.1}\" y1=\"{y:.1}\" y2=\"{y:.1}\"/>"
        );
    }
    svg.push_str("</g><g class=\"dappr-chart-ticks\">");
    for (value, text) in &y_ticks {
        let _ = write!(
            svg,
            "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\">{}</text>",
            left - 8.0,
            y_scale.at(*value) + FONT_SIZE / 3.0,
            escape(text)
        );
    }
    for (x, text) in &x_ticks {
        // Centred under its position, unless that would run off an edge of
        // the drawing: then it is pulled back inside.
        let half = text_width(text) / 2.0;
        let (x, anchor) = if x + half > width {
            (x.min(width), "end")
        } else if x - half < 0.0 {
            (x.max(0.0), "start")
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

    // The baseline: zero if it is in view (bars and areas grow from it),
    // else the bottom of the plot.
    let baseline = if y_first <= 0.0 && y_last >= 0.0 {
        y_scale.at(0.0)
    } else {
        bottom
    };

    // Hover aids drawn under the marks; the component moves and shows them.
    match kind {
        ChartKind::Bar | ChartKind::Histogram => {
            let _ = write!(
                svg,
                "<rect class=\"dappr-chart-band\" visibility=\"hidden\" y=\"{top:.1}\" width=\"{band:.1}\" height=\"{:.1}\"/>",
                bottom - top
            );
        }
        ChartKind::Line | ChartKind::Area => {
            let _ = write!(
                svg,
                "<line class=\"dappr-chart-crosshair\" visibility=\"hidden\" y1=\"{top:.1}\" y2=\"{bottom:.1}\"/>"
            );
        }
        ChartKind::Scatter => {}
    }

    // Marks.
    match kind {
        ChartKind::Line | ChartKind::Area => {
            for (index, series) in series.iter().enumerate() {
                // A missing value breaks the line rather than being bridged:
                // collect the unbroken runs of points. Only an x where a split
                // series has no row at all is passed over.
                let mut runs: Vec<Vec<(f64, f64)>> = Vec::new();
                let mut pen_down = false;
                for (position, point) in series.points.iter().enumerate() {
                    match point {
                        Some(point) => {
                            if !pen_down {
                                runs.push(Vec::new());
                            }
                            runs.last_mut()
                                .expect("a run was just started")
                                .push((rows[position].x, point.y));
                            pen_down = true;
                        }
                        None if absent
                            .get(index)
                            .is_some_and(|rows| rows[row_indices[position]]) => {}
                        None => pen_down = false,
                    }
                }
                if kind == ChartKind::Area {
                    // The wash under each run, down to the baseline.
                    let mut fill = String::new();
                    for run in runs.iter().filter(|run| run.len() > 1) {
                        let _ = write!(fill, "M{:.1},{baseline:.1}", run[0].0);
                        for (x, y) in run {
                            let _ = write!(fill, "L{x:.1},{y:.1}");
                        }
                        let _ = write!(fill, "L{:.1},{baseline:.1}Z", run[run.len() - 1].0);
                    }
                    let _ = write!(
                        svg,
                        "<path class=\"dappr-chart-area dappr-s{index}\" d=\"{fill}\"/>"
                    );
                }
                let mut path = String::new();
                for run in &runs {
                    for (i, (x, y)) in run.iter().enumerate() {
                        let command = if i == 0 { 'M' } else { 'L' };
                        let _ = write!(path, "{command}{x:.1},{y:.1}");
                    }
                }
                let _ = write!(
                    svg,
                    "<path class=\"dappr-chart-line dappr-s{index}\" d=\"{path}\"/>"
                );
                // A value with gaps on both sides has no line to belong to:
                // draw it as a dot.
                for run in runs.iter().filter(|run| run.len() == 1) {
                    let _ = write!(
                        svg,
                        "<circle class=\"dappr-chart-dot dappr-s{index}\" cx=\"{:.1}\" cy=\"{:.1}\" r=\"4\"/>",
                        run[0].0, run[0].1
                    );
                }
            }
        }
        ChartKind::Bar | ChartKind::Histogram => {
            let count = series.len() as f64;
            let (bar_width, group_width) = if histogram.is_some() {
                // A bar spans its range, less the 2px gap between neighbours.
                let bar = (band - 2.0).max(1.0);
                (bar, bar)
            } else if stacked {
                let bar = (band * 0.8).clamp(1.0, 24.0);
                (bar, bar)
            } else {
                // Thin bars (24px at most) with a 2px gap between neighbours.
                let bar = ((band * 0.8 - 2.0 * (count - 1.0)) / count).clamp(1.0, 24.0);
                (bar, bar * count + 2.0 * (count - 1.0))
            };
            // In a stack, only the outermost segment of each bar is rounded.
            let outermost = |row: usize, index: usize, upward: bool| {
                !stacks.iter().enumerate().skip(index + 1).any(|(_, other)| {
                    other[row].is_some_and(|(from, to)| (to >= from) == upward && to != from)
                })
            };
            for (index, series) in series.iter().enumerate() {
                let _ = write!(svg, "<g class=\"dappr-chart-bars dappr-s{index}\">");
                for (position, point) in series.points.iter().enumerate() {
                    let Some(point) = point else { continue };
                    let path = if stacked {
                        let Some((from, to)) = stacks[index][position] else {
                            continue;
                        };
                        if from == to {
                            continue;
                        }
                        let upward = to >= from;
                        let (mut y_from, y_to) = (y_scale.at(from), y_scale.at(to));
                        // A 2px gap separates a segment from the one before it.
                        if from != 0.0 && (y_from - y_to).abs() > 3.0 {
                            y_from += if upward { -2.0 } else { 2.0 };
                        }
                        bar_path(
                            rows[position].x - bar_width / 2.0,
                            bar_width,
                            y_from,
                            y_to,
                            outermost(position, index, upward),
                        )
                    } else {
                        if point.value == 0.0 {
                            continue;
                        }
                        let x =
                            rows[position].x - group_width / 2.0 + index as f64 * (bar_width + 2.0);
                        bar_path(x, bar_width, baseline, point.y, true)
                    };
                    let _ = write!(svg, "<path d=\"{path}\"/>");
                }
                svg.push_str("</g>");
            }
        }
        ChartKind::Scatter => {
            for (index, series) in series.iter().enumerate() {
                let _ = write!(svg, "<g class=\"dappr-chart-dots dappr-s{index}\">");
                for (position, point) in series.points.iter().enumerate() {
                    if let Some(point) = point {
                        let _ = write!(
                            svg,
                            "<circle class=\"dappr-chart-dot\" cx=\"{:.1}\" cy=\"{:.1}\" r=\"4\"/>",
                            rows[position].x, point.y
                        );
                    }
                }
                svg.push_str("</g>");
            }
        }
    }

    // The baseline goes over the marks, so bars and fills end cleanly on it.
    let _ = write!(
        svg,
        "<line class=\"dappr-chart-baseline\" x1=\"{left:.1}\" x2=\"{right:.1}\" y1=\"{baseline:.1}\" y2=\"{baseline:.1}\"/>"
    );

    // Line-end labels, unless two of them would overlap (lines that end
    // close together are left to the legend).
    if end_labels {
        let ends: Vec<(usize, f64, f64)> = series
            .iter()
            .enumerate()
            .filter_map(|(index, series)| {
                let position = series.points.iter().rposition(Option::is_some)?;
                Some((index, rows[position].x, series.points[position]?.y))
            })
            .collect();
        let mut ys: Vec<f64> = ends.iter().map(|end| end.2).collect();
        ys.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let clear = ys
            .windows(2)
            .all(|pair| pair[1] - pair[0] >= FONT_SIZE + 3.0);
        if clear {
            svg.push_str("<g class=\"dappr-chart-end-labels\">");
            for (index, x, y) in ends {
                let _ = write!(
                    svg,
                    "<text x=\"{:.1}\" y=\"{:.1}\">{}</text>",
                    x + 8.0,
                    y + FONT_SIZE / 3.0,
                    escape(&shorten(&series[index].name))
                );
            }
            svg.push_str("</g>");
        }
    }

    // Hover dots drawn over the marks; hidden until the component shows them.
    if matches!(kind, ChartKind::Line | ChartKind::Area | ChartKind::Scatter) {
        for index in 0..series.len() {
            let _ = write!(
                svg,
                "<circle class=\"dappr-chart-hover dappr-s{index}\" visibility=\"hidden\" r=\"5\"/>"
            );
        }
    }
    svg.push_str("</svg>");

    if let Some(text) = &mut note {
        if kind == ChartKind::Scatter {
            text.push_str(" (a scatter chart keeps to three so the colours stay distinct)");
        }
    }

    Plot {
        svg,
        layout: Some(Layout {
            kind,
            horizontal: false,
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
