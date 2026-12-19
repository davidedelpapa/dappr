//! The axes: round tick values, and the scale from data to pixels, even or
//! logarithmic.

/// Round tick values covering `min..=max`: returns the first tick, the step
/// and how many ticks there are. The ticks land on 1, 2, 2.5 or 5 times a
/// power of ten.
pub(super) fn nice_ticks(min: f64, max: f64, target: usize) -> (f64, f64, usize) {
    ticks(min, max, target, false)
}

/// [`nice_ticks`] for counts: the step is a whole number (1, 2, 5, 10, 20,
/// 25, 50...), so no tick falls between two counts.
pub(super) fn whole_ticks(min: f64, max: f64, target: usize) -> (f64, f64, usize) {
    ticks(min, max, target, true)
}

fn ticks(min: f64, max: f64, target: usize, whole: bool) -> (f64, f64, usize) {
    let (min, max) = if min == max {
        let pad = if min == 0.0 { 1.0 } else { min.abs() * 0.1 };
        (min - pad, max + pad)
    } else {
        (min, max)
    };
    let mut raw_step = (max - min) / target.max(1) as f64;
    if whole {
        raw_step = raw_step.max(1.0);
    }
    let magnitude = 10f64.powf(raw_step.log10().floor());
    let step = [1.0, 2.0, 2.5, 5.0, 10.0]
        .iter()
        .map(|m| m * magnitude)
        .filter(|step| !whole || (step - step.round()).abs() < 1e-9)
        .find(|step| *step >= raw_step)
        .unwrap_or(10.0 * magnitude);
    let first = (min / step).floor() * step;
    let last = (max / step).ceil() * step;
    let count = ((last - first) / step).round() as usize + 1;
    (first, step, count)
}

/// `min..=max` widened by `fraction` of its span at both ends, so values at
/// the extremes do not end up on the edge of the plot once the ticks are
/// rounded. An end that is zero or beyond stays on its side of zero: data
/// that is never negative gets no negative tick.
pub(super) fn padded(min: f64, max: f64, fraction: f64) -> (f64, f64) {
    let pad = (max - min).abs() * fraction;
    let low = if min >= 0.0 {
        (min - pad).max(0.0)
    } else {
        min - pad
    };
    let high = if max <= 0.0 {
        (max + pad).min(0.0)
    } else {
        max + pad
    };
    (low, high)
}

/// Ticks for a log scale covering `min..=max` (both above zero). The first
/// and last are the ends of the axis. Within a few decades they land on 1, 2
/// and 5 times a power of ten (100, 200, 500, 1,000); over more, on powers
/// of ten, every other one or fewer when there are too many for `target`.
pub(super) fn log_ticks(min: f64, max: f64, target: usize) -> Vec<f64> {
    let target = target.max(2);
    let (low, high) = (min.log10().floor() as i32, max.log10().ceil() as i32);
    // 1, 2 and 5 times each power of ten, the last one at or below `min`
    // to the first one at or above `max`.
    let marks: Vec<f64> = (low..=high)
        .flat_map(|power| [1.0, 2.0, 5.0].map(|m| m * 10f64.powi(power)))
        .collect();
    let first = marks
        .iter()
        .rposition(|m| *m <= min * (1.0 + 1e-9))
        .unwrap_or(0);
    let last = marks
        .iter()
        .position(|m| *m >= max * (1.0 - 1e-9))
        .unwrap_or(marks.len() - 1);
    let last = last.max(first + 1);
    if last - first < target + 2 {
        return marks[first..=last].to_vec();
    }
    // Powers of ten, `every` decades apart.
    let high = high.max(low + 1);
    let every = ((high - low) as f64 / target as f64).ceil().max(1.0) as i32;
    let count = ((high - low) as f64 / every as f64).ceil() as i32;
    (0..=count).map(|i| 10f64.powi(low + i * every)).collect()
}

pub(super) struct Scale {
    pub(super) domain: (f64, f64),
    pub(super) range: (f64, f64),
    /// Logarithmic: equal ratios take equal room (1 to 10 as much as 10 to
    /// 100). The domain is then above zero.
    pub(super) log: bool,
}

impl Scale {
    /// A scale, even (equal differences take equal room) or logarithmic
    /// as `log` says.
    pub(super) fn new(domain: (f64, f64), range: (f64, f64), log: bool) -> Scale {
        Scale { domain, range, log }
    }

    pub(super) fn at(&self, value: f64) -> f64 {
        let (r0, r1) = self.range;
        let (d0, d1, value) = if self.log {
            // A value at or below zero (where a bar starts) goes to the
            // start of the axis.
            let (d0, d1) = self.domain;
            (d0.log10(), d1.log10(), value.max(d0).log10())
        } else {
            (self.domain.0, self.domain.1, value)
        };
        if d1 == d0 {
            return (r0 + r1) / 2.0;
        }
        r0 + (value - d0) / (d1 - d0) * (r1 - r0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nice_ticks_land_on_round_numbers() {
        assert_eq!(nice_ticks(0.0, 200.0, 5), (0.0, 50.0, 5));
        assert_eq!(nice_ticks(80.0, 200.0, 5), (75.0, 25.0, 6));
        assert_eq!(nice_ticks(-30.0, 70.0, 5), (-40.0, 20.0, 7));
        let (first, step, count) = nice_ticks(0.12, 0.47, 5);
        assert!((first - 0.1).abs() < 1e-12 && (step - 0.1).abs() < 1e-12 && count == 5);
        // A single value still gets a range around it.
        let (first, step, count) = nice_ticks(5.0, 5.0, 5);
        assert!(first < 5.0 && first + step * (count - 1) as f64 > 5.0);
    }

    #[test]
    fn whole_ticks_never_fall_between_counts() {
        // nice_ticks would step by 2.5 here.
        assert_eq!(nice_ticks(0.0, 12.0, 5), (0.0, 2.5, 6));
        assert_eq!(whole_ticks(0.0, 12.0, 5), (0.0, 5.0, 4));
        assert_eq!(whole_ticks(0.0, 1.0, 5), (0.0, 1.0, 2));
        assert_eq!(whole_ticks(0.0, 3.0, 5), (0.0, 1.0, 4));
        assert_eq!(whole_ticks(0.0, 120.0, 5), (0.0, 25.0, 6));
    }

    #[test]
    fn log_ticks_use_1_2_5_over_a_few_decades_and_powers_of_ten_over_many() {
        assert_eq!(log_ticks(3.0, 70.0, 5), [2.0, 5.0, 10.0, 20.0, 50.0, 100.0]);
        assert_eq!(log_ticks(100.0, 1000.0, 5), [100.0, 200.0, 500.0, 1000.0]);
        // Within one 1-2-5 step: still two ticks, around the values.
        assert_eq!(log_ticks(250.0, 400.0, 5), [200.0, 500.0]);
        assert_eq!(log_ticks(10.0, 1e8, 5), [10.0, 1e3, 1e5, 1e7, 1e9]);
        assert_eq!(
            log_ticks(12.0, 9_000.0, 5),
            [10.0, 100.0, 1_000.0, 10_000.0]
        );
        let small = log_ticks(0.003, 0.4, 5);
        assert!((small[0] - 0.001).abs() < 1e-12 && (small[small.len() - 1] - 1.0).abs() < 1e-12);
    }

    #[test]
    fn a_log_scale_gives_equal_ratios_equal_room() {
        let scale = Scale::new((1.0, 1000.0), (0.0, 300.0), true);
        assert!((scale.at(10.0) - 100.0).abs() < 1e-9);
        assert!((scale.at(100.0) - 200.0).abs() < 1e-9);
        // Zero, where a bar starts, is the start of the axis.
        assert_eq!(scale.at(0.0), 0.0);
    }

    #[test]
    fn padding_widens_the_range_but_does_not_cross_zero() {
        assert_eq!(padded(100.0, 200.0, 0.1), (90.0, 210.0));
        assert_eq!(padded(0.0, 200.0, 0.1), (0.0, 220.0));
        assert_eq!(padded(5.0, 200.0, 0.1), (0.0, 219.5));
        assert_eq!(padded(-200.0, 0.0, 0.1), (-220.0, 0.0));
        assert_eq!(padded(-100.0, 100.0, 0.1), (-120.0, 120.0));
        assert_eq!(padded(7.0, 7.0, 0.1), (7.0, 7.0));
    }
}
