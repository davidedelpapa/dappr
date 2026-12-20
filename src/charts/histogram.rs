//! Histogram bins: the tidy ranges a histogram counts rows in.
use crate::data::table::DTable;

/// The ranges a histogram counts in: `counts[i]` rows fall in
/// `first + i * step .. first + (i + 1) * step`. On a log scale (`log`),
/// `first` and `step` are powers of ten: the ranges are even on that scale.
pub(super) struct Bins {
    pub(super) first: f64,
    pub(super) step: f64,
    pub(super) counts: Vec<usize>,
    pub(super) log: bool,
}

impl Bins {
    /// Edge `i`: the start of range `i`, or the end of the last one for
    /// `i == counts.len()`.
    pub(super) fn edge(&self, i: usize) -> f64 {
        let at = self.first + self.step * i as f64;
        if self.log {
            10f64.powf(at)
        } else {
            at
        }
    }

    /// Edge `i` as written for a reader: on a log scale, to three
    /// significant figures (`1.78`, not `1.7782794100389228`).
    pub(super) fn shown_edge(&self, i: usize) -> f64 {
        if self.log {
            significant(self.edge(i), 3)
        } else {
            self.edge(i)
        }
    }

    /// The middle of range `i`, as the axis places it.
    pub(super) fn middle(&self, i: usize) -> f64 {
        let at = self.first + self.step * (i as f64 + 0.5);
        if self.log {
            10f64.powf(at)
        } else {
            at
        }
    }

    /// Whether edge `i` is a power of ten on a log scale: where the axis
    /// labels it.
    pub(super) fn at_power_of_ten(&self, i: usize) -> bool {
        let at = self.first + self.step * i as f64;
        self.log && (at - at.round()).abs() < 1e-9
    }
}

/// `value` rounded to `figures` significant figures.
fn significant(value: f64, figures: i32) -> f64 {
    if value == 0.0 || !value.is_finite() {
        return value;
    }
    let scale = 10f64.powi(figures - 1 - value.abs().log10().floor() as i32);
    (value * scale).round() / scale
}

/// The bins for `values`, about `wanted` of them (0 picks a number from the
/// amount of data). With `log`, the values must be above zero.
pub(super) fn bins_of(values: &[f64], wanted: usize, log: bool) -> Bins {
    // With no number given: more bars for more data (Sturges' rule), within
    // sensible limits.
    let target = if wanted > 0 {
        wanted
    } else {
        ((values.len() as f64).log2().ceil() as usize + 1).clamp(5, 30)
    };
    if log {
        return log_bins(values, target);
    }
    let min = values.iter().copied().fold(f64::INFINITY, f64::min);
    let max = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    // Tidy ranges: a width of 1, 2, 2.5 or 5 times a power of ten -- the
    // one that gives a number of bars closest to the number wanted.
    let (min, max) = if min == max {
        let pad = if min == 0.0 { 1.0 } else { min.abs() * 0.1 };
        (min - pad, max + pad)
    } else {
        (min, max)
    };
    let magnitude = 10f64.powf(((max - min) / target as f64).log10().floor());
    let (first, step, count) = [0.5, 1.0, 2.0, 2.5, 5.0, 10.0]
        .iter()
        .map(|multiple| {
            let step = multiple * magnitude;
            let first = (min / step).floor() * step;
            // The last range includes its upper edge, so a largest value
            // sitting exactly on an edge does not need a range of its own.
            let count = ((((max - first) / step) - 1e-9).ceil() as usize).max(1);
            (first, step, count)
        })
        .min_by_key(|(_, _, count)| count.abs_diff(target))
        .expect("there are candidate widths");
    let mut counts = vec![0; count];
    for value in values {
        // The largest value belongs to the last range, not one past it.
        let index = (((value - first) / step).floor() as usize).min(count - 1);
        counts[index] += 1;
    }
    Bins {
        first,
        step,
        counts,
        log: false,
    }
}

/// Bins even on a log scale: a tenth of a decade up to five decades wide,
/// whichever gives a number of bars closest to `target`.
fn log_bins(values: &[f64], target: usize) -> Bins {
    let logs: Vec<f64> = values.iter().map(|value| value.log10()).collect();
    let min = logs.iter().copied().fold(f64::INFINITY, f64::min);
    let max = logs.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let (min, max) = if min == max {
        (min - 0.5, max + 0.5)
    } else {
        (min, max)
    };
    let (first, step, count) = [0.1, 0.2, 0.25, 0.5, 1.0, 2.0, 5.0]
        .iter()
        .map(|&step| {
            let first = (min / step + 1e-9).floor() * step;
            let count = ((((max - first) / step) - 1e-9).ceil() as usize).max(1);
            (first, step, count)
        })
        .min_by_key(|(_, _, count)| count.abs_diff(target))
        .expect("there are candidate widths");
    let mut counts = vec![0; count];
    for at in logs {
        let index = (((at - first) / step + 1e-9).floor().max(0.0) as usize).min(count - 1);
        counts[index] += 1;
    }
    Bins {
        first,
        step,
        counts,
        log: true,
    }
}

/// The table a histogram of `column` draws: one row per range, with columns
/// `from`, `to` and `rows` (how many rows of `data` fall in the range).
/// `None` if the column is missing or holds no numbers.
#[cfg(test)]
pub(crate) fn histogram_table(data: &DTable, column: &str, bins: usize) -> Option<DTable> {
    histogram_table_named(data, column, bins, "rows", false)
}

/// [`histogram_table`] with the count column named `count_name`, and with
/// ranges even on a log scale when `log` (values at or below zero are then
/// left out).
pub(crate) fn histogram_table_named(
    data: &DTable,
    column: &str,
    bins: usize,
    count_name: &str,
    log: bool,
) -> Option<DTable> {
    let values: Vec<f64> = data
        .column(column)?
        .numbers()
        .into_iter()
        .filter(|v| v.is_finite() && (!log || *v > 0.0))
        .collect();
    if values.is_empty() {
        return None;
    }
    let bins = bins_of(&values, bins, log);
    let mut table = DTable::with_columns(&["from", "to", count_name]);
    for (index, count) in bins.counts.iter().enumerate() {
        table.push_row([
            bins.shown_edge(index),
            bins.shown_edge(index + 1),
            *count as f64,
        ]);
    }
    Some(table)
}
