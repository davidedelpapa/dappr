//! Histogram bins: the tidy ranges a histogram counts rows in.
use crate::data::table::DTable;

/// The ranges a histogram counts in: `counts[i]` rows fall in
/// `first + i * step .. first + (i + 1) * step`.
pub(super) struct Bins {
    pub(super) first: f64,
    pub(super) step: f64,
    pub(super) counts: Vec<usize>,
}

pub(super) fn bins_of(values: &[f64], wanted: usize) -> Bins {
    let min = values.iter().copied().fold(f64::INFINITY, f64::min);
    let max = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    // With no number given: more bars for more data (Sturges' rule), within
    // sensible limits.
    let target = if wanted > 0 {
        wanted
    } else {
        ((values.len() as f64).log2().ceil() as usize + 1).clamp(5, 30)
    };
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
    }
}

/// The table a histogram of `column` draws: one row per range, with columns
/// `from`, `to` and `rows` (how many rows of `data` fall in the range).
/// `None` if the column is missing or holds no numbers.
pub fn histogram_table(data: &DTable, column: &str, bins: usize) -> Option<DTable> {
    histogram_table_named(data, column, bins, "rows")
}

/// [`histogram_table`] with the count column named `count_name`.
pub(crate) fn histogram_table_named(
    data: &DTable,
    column: &str,
    bins: usize,
    count_name: &str,
) -> Option<DTable> {
    let values: Vec<f64> = data
        .column(column)?
        .numbers()
        .into_iter()
        .filter(|v| v.is_finite())
        .collect();
    if values.is_empty() {
        return None;
    }
    let bins = bins_of(&values, bins);
    let mut table = DTable::with_columns(&["from", "to", count_name]);
    for (index, count) in bins.counts.iter().enumerate() {
        let from = bins.first + bins.step * index as f64;
        table.push_row([from, from + bins.step, *count as f64]);
    }
    Some(table)
}
