//! The value axis: round tick values, and the scale from data to pixels.

/// Round tick values covering `min..=max`: returns the first tick, the step
/// and how many ticks there are. The ticks land on 1, 2, 2.5 or 5 times a
/// power of ten.
pub(super) fn nice_ticks(min: f64, max: f64, target: usize) -> (f64, f64, usize) {
    let (min, max) = if min == max {
        let pad = if min == 0.0 { 1.0 } else { min.abs() * 0.1 };
        (min - pad, max + pad)
    } else {
        (min, max)
    };
    let raw_step = (max - min) / target.max(1) as f64;
    let magnitude = 10f64.powf(raw_step.log10().floor());
    let step = [1.0, 2.0, 2.5, 5.0, 10.0]
        .iter()
        .map(|m| m * magnitude)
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

pub(super) struct Scale {
    pub(super) domain: (f64, f64),
    pub(super) range: (f64, f64),
}

impl Scale {
    pub(super) fn at(&self, value: f64) -> f64 {
        let (d0, d1) = self.domain;
        let (r0, r1) = self.range;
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
    fn padding_widens_the_range_but_does_not_cross_zero() {
        assert_eq!(padded(100.0, 200.0, 0.1), (90.0, 210.0));
        assert_eq!(padded(0.0, 200.0, 0.1), (0.0, 220.0));
        assert_eq!(padded(5.0, 200.0, 0.1), (0.0, 219.5));
        assert_eq!(padded(-200.0, 0.0, 0.1), (-220.0, 0.0));
        assert_eq!(padded(-100.0, 100.0, 0.1), (-120.0, 120.0));
        assert_eq!(padded(7.0, 7.0, 0.1), (7.0, 7.0));
    }
}
