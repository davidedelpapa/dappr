//! One series per value of a column. `series_by("crate")` turns a long
//! table, with a row per date and crate, into the wide one a chart draws,
//! with a column per crate.
use super::dates::{parse_date, parse_date_with};
use super::{ChartKind, ChartSpec};
use crate::data::table::{Cell, DColumn, DTable};
use std::borrow::Cow;
use std::cmp::Ordering;
use std::collections::HashMap;

/// What a chart draws: its spec and its table, once `series_by` has split
/// them.
pub(crate) struct Prepared<'a> {
    /// The spec, with one `y` column per series.
    pub spec: Cow<'a, ChartSpec>,
    /// The table: `x`, then one column per series.
    pub data: Cow<'a, DTable>,
    /// Per series, per row of `data`: `true` where the series has no row at
    /// that x. A line passes over those, but breaks where a row's value is
    /// missing. Empty when nothing was split.
    pub absent: Vec<Vec<bool>>,
    /// Per drawn series, its colour, from [`SeriesColours::assign`]. A
    /// series past the end has the colour of its place.
    pub colours: Vec<usize>,
}

impl Prepared<'_> {
    /// The colour of the drawn series at `index`.
    pub fn colour(&self, index: usize) -> usize {
        self.colours.get(index).copied().unwrap_or(index)
    }
}

/// Which colour each series of a chart has, remembered from one drawing to
/// the next: a series keeps its colour for as long as the chart shows it,
/// whichever others come and go.
#[derive(Default)]
pub(crate) struct SeriesColours {
    /// Per colour, the series that has it.
    taken: Vec<Option<String>>,
}

impl SeriesColours {
    /// The colours of `names`. Those that were there keep theirs, and new
    /// ones take the first that is free, in order: at first, the colour of
    /// each series is its place.
    ///
    /// Without names, nothing is forgotten: a chart is empty for a moment
    /// while its data loads again.
    pub fn assign(&mut self, names: &[String]) -> Vec<usize> {
        if names.is_empty() {
            return Vec::new();
        }
        let mut before = std::mem::take(&mut self.taken);
        // (Taken out as it is found: a column can be drawn twice.)
        let mut colours: Vec<Option<usize>> = names
            .iter()
            .map(|name| {
                let at = before
                    .iter()
                    .position(|taken| taken.as_deref() == Some(name))?;
                before[at] = None;
                Some(at)
            })
            .collect();
        for index in 0..names.len() {
            if colours[index].is_none() {
                let free = (0..).find(|colour| !colours.contains(&Some(*colour)));
                colours[index] = free;
            }
        }
        let colours: Vec<usize> = colours.into_iter().flatten().collect();
        for (name, colour) in names.iter().zip(&colours) {
            if self.taken.len() <= *colour {
                self.taken.resize(colour + 1, None);
            }
            self.taken[*colour] = Some(name.clone());
        }
        colours
    }
}

/// A row of the split table: its x value, and the rows of the data it
/// gathers.
type Gathered = (Cell, Vec<usize>);

/// Splits `data` by `spec.series_by`, or passes both through when there is
/// nothing to split. An `Err` is the message to draw instead of the chart.
pub(crate) fn prepare<'a>(spec: &'a ChartSpec, data: &'a DTable) -> Result<Prepared<'a>, String> {
    // (A histogram counts one column: there is nothing to split.)
    let Some(by) = spec
        .series_by
        .as_deref()
        .filter(|_| spec.kind != ChartKind::Histogram)
    else {
        return Ok(Prepared {
            spec: Cow::Borrowed(spec),
            data: Cow::Borrowed(data),
            absent: Vec::new(),
            colours: Vec::new(),
        });
    };
    let missing = |name: &str| format!("No column named \"{name}\"");
    let x_cells = data
        .column(&spec.x)
        .ok_or_else(|| missing(&spec.x))?
        .cells();
    let by_cells = data.column(by).ok_or_else(|| missing(by))?.cells();
    let [y] = spec.y.as_slice() else {
        return Err(format!("Give one y column to split by \"{by}\""));
    };
    let y_cells = data.column(y).ok_or_else(|| missing(y))?.cells();

    // The series, in the order their values first appear, and the series
    // of each row (none for a row without a value in `by`).
    let mut names: Vec<String> = Vec::new();
    let mut index_of: HashMap<String, usize> = HashMap::new();
    let row_series: Vec<Option<usize>> = by_cells
        .iter()
        .map(|cell| {
            if cell.is_null() {
                return None;
            }
            // As written in the data: a year is "2024", not "2,024".
            let name = cell.to_string();
            let index = *index_of.entry(name.clone()).or_insert(names.len());
            if index == names.len() {
                names.push(name);
            }
            Some(index)
        })
        .collect();
    if names.is_empty() {
        return Err("No data to plot".to_string());
    }

    // The rows of the split table, each with the rows of `data` it gathers.
    let rows = (0..data.n_rows()).filter(|&i| row_series[i].is_some());
    let gathered: Vec<Gathered> = if spec.kind == ChartKind::Scatter {
        // Every row is a dot of its own.
        rows.map(|i| (x_cells[i].clone(), vec![i])).collect()
    } else {
        // One row per x value, in the order they first appear...
        let mut gathered: Vec<Gathered> = Vec::new();
        let mut row_of: HashMap<String, usize> = HashMap::new();
        for i in rows {
            let key = format!("{:?}", x_cells[i]);
            match row_of.get(&key) {
                Some(&row) => gathered[row].1.push(i),
                None => {
                    row_of.insert(key, gathered.len());
                    gathered.push((x_cells[i].clone(), vec![i]));
                }
            }
        }
        // ...then along x, when x is numbers or dates.
        in_order_along_x(spec, gathered)
    };

    // Each series' value in each row: the sum of its rows' values there.
    let mut values: Vec<Vec<Cell>> = vec![Vec::with_capacity(gathered.len()); names.len()];
    let mut absent: Vec<Vec<bool>> = vec![vec![true; gathered.len()]; names.len()];
    for (row, (_, members)) in gathered.iter().enumerate() {
        let mut sums: Vec<Option<f64>> = vec![None; names.len()];
        for &i in members {
            let series = row_series[i].expect("only rows with a series are gathered");
            absent[series][row] = false;
            if let Some(value) = y_cells[i].as_f64().filter(|v| v.is_finite()) {
                *sums[series].get_or_insert(0.0) += value;
            }
        }
        for (series, sum) in sums.into_iter().enumerate() {
            values[series].push(sum.map_or(Cell::Null, Cell::Number));
        }
    }

    // A series named like the x column would be read as x: an invisible
    // mark at the end of x's name tells them apart.
    let mut x_name = spec.x.clone();
    while names.contains(&x_name) {
        x_name.push('\u{200B}');
    }
    let mut table = DTable::new();
    table.set_title(data.title());
    table.push_column(DColumn::from_values(
        &x_name,
        gathered.into_iter().map(|(x, _)| x),
    ));
    for (name, cells) in names.iter().zip(values) {
        table.push_column(DColumn::from_values(name, cells));
    }

    let mut split = spec.clone();
    split.x = x_name;
    split.y = names;
    split.series_by = None;
    Ok(Prepared {
        spec: Cow::Owned(split),
        data: Cow::Owned(table),
        absent,
        colours: Vec::new(),
    })
}

/// The rows in order along x, when x is numbers or dates: a line joins its
/// points in row order. Rows without an x go last. Other x values are
/// categories, and keep the order they first appear in.
fn in_order_along_x(spec: &ChartSpec, gathered: Vec<Gathered>) -> Vec<Gathered> {
    let read_date = |text: &str| match &spec.date_format {
        Some(format) => parse_date_with(text, format),
        None => parse_date(text),
    };
    let numbers = gathered
        .iter()
        .all(|(x, _)| matches!(x, Cell::Number(_) | Cell::Null));
    let positions: Option<Vec<Option<f64>>> = gathered
        .iter()
        .map(|(x, _)| match x {
            Cell::Null => Some(None),
            Cell::Number(number) if numbers => Some(Some(*number)),
            Cell::Text(text) if !numbers => read_date(text).map(Some),
            _ => None,
        })
        .collect();
    let Some(positions) = positions else {
        return gathered;
    };
    let mut rows: Vec<(Option<f64>, Gathered)> = positions.into_iter().zip(gathered).collect();
    // A stable sort: rows at the same x keep their order.
    rows.sort_by(|(a, _), (b, _)| match (a, b) {
        (Some(a), Some(b)) => a.partial_cmp(b).unwrap_or(Ordering::Equal),
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => Ordering::Equal,
    });
    rows.into_iter().map(|(_, row)| row).collect()
}

#[cfg(test)]
mod tests {
    use super::SeriesColours;

    fn assign(colours: &mut SeriesColours, names: &[&str]) -> Vec<usize> {
        let names: Vec<String> = names.iter().map(|name| name.to_string()).collect();
        colours.assign(&names)
    }

    #[test]
    fn a_series_keeps_its_colour_while_it_is_shown() {
        let mut colours = SeriesColours::default();
        // At first, by place.
        assert_eq!(assign(&mut colours, &["serde", "tokio", "rand"]), [0, 1, 2]);
        // Whichever goes, and in whatever order the rest comes.
        assert_eq!(assign(&mut colours, &["rand", "serde"]), [2, 0]);
        // A new one takes the first colour that is free...
        assert_eq!(assign(&mut colours, &["syn", "rand", "serde"]), [1, 2, 0]);
        // ...so one that comes back may find its colour taken.
        assert_eq!(
            assign(&mut colours, &["tokio", "syn", "rand", "serde"]),
            [3, 1, 2, 0]
        );
        assert_eq!(assign(&mut colours, &["tokio"]), [3]);
        // All new: from the first colour again.
        assert_eq!(assign(&mut colours, &["quote", "libc"]), [0, 1]);
    }

    #[test]
    fn an_empty_chart_forgets_nothing() {
        let mut colours = SeriesColours::default();
        assign(&mut colours, &["serde", "tokio"]);
        assert!(assign(&mut colours, &[]).is_empty());
        assert_eq!(assign(&mut colours, &["tokio"]), [1]);
    }

    #[test]
    fn colours_stay_within_the_number_of_series_drawn() {
        let mut colours = SeriesColours::default();
        assign(&mut colours, &["a", "b", "c"]);
        for names in [["b", "c", "d"], ["d", "e", "b"], ["f", "b", "e"]] {
            let mut given = assign(&mut colours, &names);
            given.sort();
            assert_eq!(given, [0, 1, 2], "{names:?}");
        }
    }

    #[test]
    fn a_column_drawn_twice_gets_two_colours() {
        let mut colours = SeriesColours::default();
        assert_eq!(assign(&mut colours, &["a", "a", "b"]), [0, 1, 2]);
        assert_eq!(assign(&mut colours, &["a", "a", "b"]), [0, 1, 2]);
    }
}
