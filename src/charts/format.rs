//! Text and numbers: escaping, shortening, and numbers formatted for
//! reading.
use super::{CHAR_WIDTH, MAX_LABEL_CHARS};

/// Escapes text for use in SVG/HTML content and attribute values.
pub fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
    }
    out
}

pub(super) fn shorten(text: &str) -> String {
    if text.chars().count() <= MAX_LABEL_CHARS {
        text.to_string()
    } else {
        let head: String = text.chars().take(MAX_LABEL_CHARS - 1).collect();
        format!("{head}\u{2026}")
    }
}

pub(super) fn text_width(text: &str) -> f64 {
    text.chars().count() as f64 * CHAR_WIDTH
}

/// Adds thousands separators to the integer part of a plain decimal number.
pub(crate) fn group_thousands(number: &str) -> String {
    let (sign, rest) = match number.strip_prefix('-') {
        Some(rest) => ("-", rest),
        None => ("", number),
    };
    let (int, frac) = match rest.split_once('.') {
        Some((int, frac)) => (int, Some(frac)),
        None => (rest, None),
    };
    let mut grouped = String::new();
    for (i, digit) in int.chars().enumerate() {
        if i > 0 && (int.len() - i) % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(digit);
    }
    match frac {
        Some(frac) => format!("{sign}{grouped}.{frac}"),
        None => format!("{sign}{grouped}"),
    }
}

/// A value as shown in a read-out: without floating-point noise, with
/// thousands separators (`1,234.5`).
pub fn format_value(value: f64) -> String {
    if !value.is_finite() {
        return value.to_string();
    }
    let cleaned = (value * 1e10).round() / 1e10;
    if cleaned.abs() >= 1e15 {
        return cleaned.to_string();
    }
    group_thousands(&cleaned.to_string())
}

/// A number shortened for a headline figure: `12.9K`, `4.2M` and `1.3B` from
/// ten thousand, and below that in full, whole from a thousand (`1,284`),
/// with one decimal from a hundred (`252.7`) and two below (`5.68`). A figure
/// that moves past a thousand as the data changes keeps its look.
pub fn format_compact(value: f64) -> String {
    if !value.is_finite() {
        return value.to_string();
    }
    let (scaled, suffix) = match value.abs() {
        v if v >= 1e9 => (value / 1e9, "B"),
        v if v >= 1e6 => (value / 1e6, "M"),
        v if v >= 1e4 => (value / 1e3, "K"),
        v => {
            let rounded = match v {
                v if v >= 1000.0 => value.round(),
                v if v >= 100.0 => (value * 10.0).round() / 10.0,
                _ => (value * 100.0).round() / 100.0,
            };
            return format_value(rounded);
        }
    };
    // Three significant digits: 12.9K, 129K, 1.29M.
    let decimals = match scaled.abs() {
        v if v >= 100.0 => 0,
        v if v >= 10.0 => 1,
        _ => 2,
    };
    let text = format!("{scaled:.decimals$}");
    let text = if text.contains('.') {
        text.trim_end_matches('0').trim_end_matches('.')
    } else {
        &text
    };
    format!("{text}{suffix}")
}

/// A tick label. Axes that reach 10,000 use compact labels (`10K`, `1.5M`)
/// throughout; smaller ones are written in full (`2,500`, `0.25`).
/// A tick on a log axis: `1`, `20`, `500`, `1,000`, or with `compact`
/// (an axis that reaches ten thousand) `1K`, `20K`, `5M`.
pub(super) fn format_log_tick(value: f64, compact: bool) -> String {
    if compact && value >= 1000.0 {
        format_tick(value, 1.0, true)
    } else {
        format_value(value)
    }
}

/// When the values on a log axis that are at or below zero were left out:
/// says how many, or `None` when there were none.
pub(super) fn left_out_note(count: usize) -> Option<String> {
    match count {
        0 => None,
        1 => Some("Left out 1 value at or below zero: a log scale cannot show it".to_string()),
        n => Some(format!(
            "Left out {n} values at or below zero: a log scale cannot show them"
        )),
    }
}

pub(super) fn format_tick(value: f64, step: f64, compact: bool) -> String {
    if compact {
        let (scaled, suffix) = match value.abs() {
            v if v >= 1e9 => (value / 1e9, "B"),
            v if v >= 1e6 => (value / 1e6, "M"),
            v if v >= 1e3 => (value / 1e3, "K"),
            _ => (value, ""),
        };
        let rounded = (scaled * 100.0).round() / 100.0;
        return format!("{rounded}{suffix}");
    }
    // As many decimals as the step needs: 0 for 50, 1 for 2.5, 2 for 0.25.
    let decimals = (0..=6usize)
        .find(|d| {
            let scaled = step * 10f64.powi(*d as i32);
            (scaled - scaled.round()).abs() < 1e-6
        })
        .unwrap_or(6);
    group_thousands(&format!("{value:.decimals$}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_are_formatted_for_reading() {
        assert_eq!(format_value(1234567.5), "1,234,567.5");
        assert_eq!(format_value(-1000.0), "-1,000");
        assert_eq!(format_value(12.0 * 34.9), "418.8");
        assert_eq!(format_tick(2500.0, 500.0, false), "2,500");
        assert_eq!(format_tick(0.25, 0.05, false), "0.25");
        // A step of 2.5 must not be rounded to whole numbers ("2", "8").
        assert_eq!(format_tick(2.5, 2.5, false), "2.5");
        assert_eq!(format_tick(5.0, 2.5, false), "5.0");
        assert_eq!(format_tick(15000.0, 5000.0, true), "15K");
        assert_eq!(format_tick(1_500_000.0, 500_000.0, true), "1.5M");
        assert_eq!(format_tick(0.0, 5000.0, true), "0");
    }

    #[test]
    fn compact_numbers_for_headline_figures() {
        for (value, text) in [
            (0.0, "0"),
            (7.0, "7"),
            (1284.0, "1,284"),
            (9999.4, "9,999"),
            (5168.6, "5,169"),
            (252.73, "252.7"),
            (-1284.5, "-1,285"),
            (12_900.0, "12.9K"),
            (129_000.0, "129K"),
            (4_200_000.0, "4.2M"),
            (1_000_000.0, "1M"),
            (1_290_000_000.0, "1.29B"),
            (-15_500.0, "-15.5K"),
            (5.6789, "5.68"),
        ] {
            assert_eq!(format_compact(value), text);
        }
    }
}
