//! Dates: reading them from text, calendar arithmetic, and the ticks of a
//! time axis. No date library is needed.

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// Days from 1970-01-01 to the given date (proleptic Gregorian calendar).
pub(crate) fn days_from_civil(year: i64, month: u32, day: u32) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let year_of_era = y.rem_euclid(400);
    let month_index = (i64::from(month) + 9) % 12;
    let day_of_year = (153 * month_index + 2) / 5 + i64::from(day) - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

/// The date that is `days` after 1970-01-01, as (year, month, day).
pub(crate) fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let day_of_era = z.rem_euclid(146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_index = (5 * day_of_year + 2) / 153;
    let day = (day_of_year - (153 * month_index + 2) / 5 + 1) as u32;
    let month = if month_index < 10 {
        month_index + 3
    } else {
        month_index - 9
    } as u32;
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    (year, month, day)
}

fn days_in_month(year: i64, month: u32) -> u32 {
    (days_from_civil(year + i64::from(month == 12), month % 12 + 1, 1)
        - days_from_civil(year, month, 1)) as u32
}

/// The month (1-12) a name stands for: `Mar`, `march`, `MARCH`. At least
/// the first three letters, and nothing that is not part of the name.
fn month_from_name(name: &str) -> Option<u32> {
    const FULL: [&str; 12] = [
        "january",
        "february",
        "march",
        "april",
        "may",
        "june",
        "july",
        "august",
        "september",
        "october",
        "november",
        "december",
    ];
    let name = name.trim_end_matches('.').to_ascii_lowercase();
    if name.len() < 3 {
        return None;
    }
    FULL.iter()
        .position(|full| full.starts_with(&name))
        .map(|index| index as u32 + 1)
}

/// A number written with exactly `len` digits.
fn fixed_digits(part: &str, len: usize) -> Option<u32> {
    (part.len() == len && part.bytes().all(|b| b.is_ascii_digit()))
        .then(|| part.parse().ok())
        .flatten()
}

/// A number written with one or two digits.
fn short_digits(part: &str) -> Option<u32> {
    ((1..=2).contains(&part.len()) && part.bytes().all(|b| b.is_ascii_digit()))
        .then(|| part.parse().ok())
        .flatten()
}

/// Days since 1970-01-01 for a date, or `None` if there is no such day.
fn checked_days(year: i64, month: u32, day: u32) -> Option<f64> {
    ((1..=12).contains(&month) && day >= 1 && day <= days_in_month(year, month))
        .then(|| days_from_civil(year, month, day) as f64)
}

/// An offset from UTC in minutes: `Z`, or a sign and hours with optional
/// minutes (`+01:00`, `-0500`, `+05`).
pub(crate) fn parse_offset(text: &str) -> Option<i32> {
    let text = text.trim();
    if text == "Z" {
        return Some(0);
    }
    let sign = match text.chars().next()? {
        '+' => 1,
        '-' => -1,
        _ => return None,
    };
    let digits = &text[1..];
    let (hours, minutes) = match digits.len() {
        2 => (fixed_digits(digits, 2)?, 0),
        4 => (
            fixed_digits(&digits[..2], 2)?,
            fixed_digits(&digits[2..], 2)?,
        ),
        5 if digits.as_bytes()[2] == b':' => (
            fixed_digits(&digits[..2], 2)?,
            fixed_digits(&digits[3..], 2)?,
        ),
        _ => return None,
    };
    (hours <= 23 && minutes <= 59).then_some(sign * (hours * 60 + minutes) as i32)
}

/// A time of day split from its offset: `14:30+01:00` is `("14:30", 60)`.
/// Without an offset the time is read as UTC.
fn split_offset(text: &str) -> Option<(&str, i32)> {
    let text = text.trim();
    if let Some(clock) = text.strip_suffix('Z') {
        Some((clock, 0))
    } else if let Some(position) = text.rfind(['+', '-']) {
        let (clock, offset) = text.split_at(position);
        Some((clock, parse_offset(offset)?))
    } else {
        Some((text, 0))
    }
}

/// A time of day (`14:30`, `14:30:15`, `14:30:15.5`) as a fraction of a day.
/// A trailing `Z` or offset (`+01:00`, `-0500`) is applied, so the result is
/// in UTC.
fn parse_time(text: &str) -> Option<f64> {
    let (clock, offset_minutes) = split_offset(text)?;
    let offset_minutes = f64::from(offset_minutes);
    let parts: Vec<&str> = clock.split(':').collect();
    let (hours, minutes, seconds) = match parts.as_slice() {
        [h, m] => (fixed_digits(h, 2)?, fixed_digits(m, 2)?, 0.0),
        [h, m, s] => (
            fixed_digits(h, 2)?,
            fixed_digits(m, 2)?,
            s.parse::<f64>().ok()?,
        ),
        _ => return None,
    };
    if hours > 23 || minutes > 59 || !(0.0..60.0).contains(&seconds) {
        return None;
    }
    let seconds_of_day = f64::from(hours) * 3600.0 + f64::from(minutes) * 60.0 + seconds;
    Some((seconds_of_day - offset_minutes * 60.0) / 86_400.0)
}

/// Reads a date or date-time as days since 1970-01-01 (with the time of day
/// as a fraction). Only forms that cannot be misread are understood:
///
/// - year first: `2026-03-05`, `2026/03/05`, `2026-03` (the first of the month);
/// - dotted, day first: `05.03.2026`;
/// - with the month named: `5 Mar 2026`, `Mar 5, 2026`, `March 2026`;
/// - any of the first two followed by `T` or a space and a time: `14:30`,
///   `14:30:15`, optionally with `Z` or an offset such as `+01:00`.
///
/// Slashed dates with the year last (`03/05/2026`) are deliberately not
/// read: they mean different days in different countries. Use
/// [`parse_date_with`] for those.
pub fn parse_date(text: &str) -> Option<f64> {
    let text = text.trim();

    // With the month named: no time of day in these forms.
    if text
        .chars()
        .any(|c| c.is_ascii_alphabetic() && c != 'T' && c != 'Z')
    {
        let parts: Vec<&str> = text
            .split([' ', ','])
            .filter(|part| !part.is_empty())
            .collect();
        let year = |part: &str| fixed_digits(part, 4).map(i64::from);
        return match parts.as_slice() {
            [d, m, y] if short_digits(d).is_some() => {
                checked_days(year(y)?, month_from_name(m)?, short_digits(d)?)
            }
            [m, d, y] => checked_days(year(y)?, month_from_name(m)?, short_digits(d)?),
            [m, y] => checked_days(year(y)?, month_from_name(m)?, 1),
            _ => None,
        };
    }

    let (date, time) = match text.split_once(['T', ' ']) {
        Some((date, time)) => (date, Some(time)),
        None => (text, None),
    };
    let days = if date.contains('.') {
        let parts: Vec<&str> = date.split('.').collect();
        match parts.as_slice() {
            [d, m, y] => checked_days(
                i64::from(fixed_digits(y, 4)?),
                fixed_digits(m, 2)?,
                fixed_digits(d, 2)?,
            )?,
            _ => return None,
        }
    } else {
        let parts: Vec<&str> = date.split(['-', '/']).collect();
        match parts.as_slice() {
            [y, m, d] => checked_days(
                i64::from(fixed_digits(y, 4)?),
                fixed_digits(m, 2)?,
                fixed_digits(d, 2)?,
            )?,
            [y, m] if time.is_none() => {
                checked_days(i64::from(fixed_digits(y, 4)?), fixed_digits(m, 2)?, 1)?
            }
            _ => return None,
        }
    };
    match time {
        Some(time) => Some(days + parse_time(time)?),
        None => Some(days),
    }
}

/// The offset from UTC, in minutes, that a date read by [`parse_date`] was
/// written in: that of its time (`2026-03-05T14:30+01:00` is 60), and 0 for
/// times without one and for dates alone.
pub(crate) fn written_offset(text: &str) -> i32 {
    let text = text.trim();
    if text
        .chars()
        .any(|c| c.is_ascii_alphabetic() && c != 'T' && c != 'Z')
    {
        return 0;
    }
    text.split_once(['T', ' '])
        .and_then(|(_, time)| split_offset(time))
        .map_or(0, |(_, offset)| offset)
}

/// Reads a date written in a format you describe, as days since 1970-01-01.
///
/// The format is the text with these stand-ins: `%Y` a four-digit year,
/// `%y` a two-digit year (2000-2099), `%m` the month as a number, `%b` its
/// name (`Mar`, `March`), `%d` the day, `%H` `%M` `%S` hours, minutes and
/// seconds. Month and day may be written with one or two digits. Everything
/// else in the format must appear as is.
///
/// ```
/// use dappr::charts::{parse_date, parse_date_with};
///
/// // The 3rd of May in the US, the 5th of March elsewhere: say which.
/// assert_eq!(parse_date_with("03/05/2026", "%m/%d/%Y"), parse_date("2026-03-05"));
/// assert_eq!(parse_date_with("03/05/2026", "%d/%m/%Y"), parse_date("2026-05-03"));
/// ```
pub fn parse_date_with(text: &str, format: &str) -> Option<f64> {
    let mut rest = text.trim();
    let (mut year, mut month, mut day) = (None, 1u32, 1u32);
    let (mut hours, mut minutes, mut seconds) = (0u32, 0u32, 0u32);

    // Takes the leading run of characters matching `keep`, up to `max` long.
    fn take<'a>(rest: &mut &'a str, max: usize, keep: fn(char) -> bool) -> &'a str {
        let end = rest
            .char_indices()
            .take(max)
            .take_while(|(_, c)| keep(*c))
            .last()
            .map_or(0, |(i, c)| i + c.len_utf8());
        let (taken, after) = rest.split_at(end);
        *rest = after;
        taken
    }
    let digit = |c: char| c.is_ascii_digit();

    let mut format = format.trim().chars();
    while let Some(c) = format.next() {
        if c != '%' {
            rest = rest.strip_prefix(c)?;
            continue;
        }
        match format.next()? {
            'Y' => year = Some(i64::from(fixed_digits(take(&mut rest, 4, digit), 4)?)),
            'y' => year = Some(2000 + i64::from(fixed_digits(take(&mut rest, 2, digit), 2)?)),
            'm' => month = short_digits(take(&mut rest, 2, digit))?,
            'd' => day = short_digits(take(&mut rest, 2, digit))?,
            'H' => hours = short_digits(take(&mut rest, 2, digit))?,
            'M' => minutes = short_digits(take(&mut rest, 2, digit))?,
            'S' => seconds = short_digits(take(&mut rest, 2, digit))?,
            'b' => month = month_from_name(take(&mut rest, 9, |c| c.is_ascii_alphabetic()))?,
            '%' => rest = rest.strip_prefix('%')?,
            _ => return None,
        }
    }
    if !rest.is_empty() || hours > 23 || minutes > 59 || seconds > 59 {
        return None;
    }
    let days = checked_days(year?, month, day)?;
    Some(days + f64::from(hours * 3600 + minutes * 60 + seconds) / 86_400.0)
}

/// Tick positions (in days, UTC) and labels for a time axis from `min` to
/// `max`, aiming for about `target` ticks on round moments: whole hours,
/// days, the first of a month, the first of a year. The moments are round,
/// and labelled, in the time `offset_minutes` from UTC.
pub(super) fn time_ticks(
    min: f64,
    max: f64,
    target: usize,
    offset_minutes: i32,
) -> Vec<(f64, String)> {
    let shift = f64::from(offset_minutes) / 1440.0;
    utc_time_ticks(min + shift, max + shift, target)
        .into_iter()
        .map(|(tick, label)| (tick - shift, label))
        .collect()
}

/// [`time_ticks`] at UTC.
fn utc_time_ticks(min: f64, max: f64, target: usize) -> Vec<(f64, String)> {
    #[derive(Clone, Copy)]
    enum Unit {
        Hours(i64),
        Days(i64),
        Months(i64),
        Years(i64),
    }
    let candidates = [
        Unit::Hours(1),
        Unit::Hours(3),
        Unit::Hours(6),
        Unit::Hours(12),
        Unit::Days(1),
        Unit::Days(2),
        Unit::Days(7),
        Unit::Days(14),
        Unit::Months(1),
        Unit::Months(3),
        Unit::Months(6),
        Unit::Years(1),
        Unit::Years(2),
        Unit::Years(5),
        Unit::Years(10),
        Unit::Years(20),
        Unit::Years(50),
        Unit::Years(100),
        Unit::Years(500),
        Unit::Years(1000),
    ];
    let length = |unit: Unit| match unit {
        Unit::Hours(n) => n as f64 / 24.0,
        Unit::Days(n) => n as f64,
        Unit::Months(n) => n as f64 * 30.44,
        Unit::Years(n) => n as f64 * 365.25,
    };
    let span = max - min;
    let target = target.max(2) as f64;
    let unit = candidates
        .into_iter()
        .find(|unit| span / length(*unit) <= target)
        .unwrap_or(Unit::Years(1000));

    let day_label = |day: i64| {
        let (_, month, day) = civil_from_days(day);
        format!("{} {day}", MONTHS[month as usize - 1])
    };
    let mut ticks = Vec::new();
    match unit {
        Unit::Hours(n) => {
            let step = n as f64 / 24.0;
            let mut tick = (min / step).ceil() * step;
            while tick <= max + 1e-9 {
                let hour = ((tick - tick.floor()) * 24.0).round() as i64 % 24;
                // Midnight is labelled with the day it starts.
                let label = if hour == 0 {
                    day_label(tick.round() as i64)
                } else {
                    format!("{hour:02}:00")
                };
                ticks.push((tick, label));
                tick += step;
            }
        }
        Unit::Days(n) => {
            let mut day = min.ceil() as i64;
            while day as f64 <= max + 1e-9 {
                ticks.push((day as f64, day_label(day)));
                day += n;
            }
        }
        Unit::Months(n) => {
            let (mut year, month, _) = civil_from_days(min.floor() as i64);
            // 0-based month, moved back to a multiple of the step.
            let mut month = (i64::from(month) - 1) / n * n;
            loop {
                let tick = days_from_civil(year, month as u32 + 1, 1) as f64;
                if tick > max + 1e-9 {
                    break;
                }
                if tick >= min - 1e-9 {
                    // The year is shown on the first tick and each January.
                    let label = if month == 0 || ticks.is_empty() {
                        format!("{} {year}", MONTHS[month as usize])
                    } else {
                        MONTHS[month as usize].to_string()
                    };
                    ticks.push((tick, label));
                }
                month += n;
                if month >= 12 {
                    month -= 12;
                    year += 1;
                }
            }
        }
        Unit::Years(n) => {
            let (first_year, _, _) = civil_from_days(min.floor() as i64);
            let mut year = first_year.div_euclid(n) * n;
            loop {
                let tick = days_from_civil(year, 1, 1) as f64;
                if tick > max + 1e-9 {
                    break;
                }
                if tick >= min - 1e-9 {
                    ticks.push((tick, year.to_string()));
                }
                year += n;
            }
        }
    }
    ticks
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_convert_to_days_and_back() {
        assert_eq!(days_from_civil(1970, 1, 1), 0);
        assert_eq!(days_from_civil(2000, 3, 1), 11_017);
        assert_eq!(civil_from_days(11_017), (2000, 3, 1));
        for days in [-800_000, -1, 0, 59, 60, 19_000, 20_517, 400_000] {
            let (y, m, d) = civil_from_days(days);
            assert_eq!(days_from_civil(y, m, d), days);
        }
        assert_eq!(days_in_month(2024, 2), 29);
        assert_eq!(days_in_month(2026, 2), 28);
        assert_eq!(days_in_month(2026, 12), 31);
    }

    #[test]
    fn parse_date_accepts_iso_forms_only() {
        assert_eq!(parse_date("1970-01-02"), Some(1.0));
        assert_eq!(parse_date("2026/03/05"), parse_date("2026-03-05"));
        assert_eq!(parse_date("2026-03"), parse_date("2026-03-01"));
        assert_eq!(parse_date("1970-01-01T12:00"), Some(0.5));
        assert_eq!(parse_date("1970-01-01 06:00:00"), Some(0.25));
        assert_eq!(parse_date(" 1970-01-01T18:00:00Z "), Some(0.75));
        for not_a_date in [
            "",
            "Jan",
            "2026",
            "1-2",
            "12-05",
            "2026-13-01",
            "2026-02-30",
            "2026-3-5",
            "20260305",
            "2026-03-05T25:00",
            "2026-03-05T10",
            "March 5",
            "2026-03 10:00",
        ] {
            assert_eq!(parse_date(not_a_date), None, "{not_a_date}");
        }
    }

    #[test]
    fn time_ticks_fall_on_round_moments() {
        let day = |text: &str| parse_date(text).unwrap();
        let labels = |from: &str, to: &str, target: usize| -> Vec<String> {
            time_ticks(day(from), day(to), target, 0)
                .into_iter()
                .map(|(_, label)| label)
                .collect()
        };
        // Two years: quarters or halves, the year shown at the start and each January.
        let ticks = labels("2025-01-01", "2026-12-31", 6);
        assert_eq!(ticks, vec!["Jan 2025", "Jul", "Jan 2026", "Jul"]);
        // A few weeks: days.
        let ticks = labels("2026-03-01", "2026-03-29", 6);
        assert_eq!(ticks, vec!["Mar 1", "Mar 8", "Mar 15", "Mar 22", "Mar 29"]);
        // Decades: years.
        assert_eq!(
            labels("1990-06-01", "2026-01-01", 5),
            vec!["2000", "2010", "2020"]
        );
        // One day: hours, with midnight named by its day.
        let ticks = labels("2026-03-05T00:00", "2026-03-06T00:00", 5);
        assert_eq!(ticks, vec!["Mar 5", "06:00", "12:00", "18:00", "Mar 6"]);
        // Every tick is inside the range.
        for (value, _) in time_ticks(day("2026-01-15"), day("2026-09-20"), 6, 0) {
            assert!(value >= day("2026-01-15") && value <= day("2026-09-20"));
        }
    }

    #[test]
    fn time_ticks_fall_on_round_moments_in_the_offset_given() {
        let day = |text: &str| parse_date(text).unwrap();
        // One day in India, from midnight to midnight there.
        let (from, to) = (day("2026-03-05T00:00+05:30"), day("2026-03-06T00:00+05:30"));
        let ticks = time_ticks(from, to, 5, 330);
        let labels: Vec<&str> = ticks.iter().map(|(_, label)| label.as_str()).collect();
        assert_eq!(labels, vec!["Mar 5", "06:00", "12:00", "18:00", "Mar 6"]);
        // Placed at those moments: "06:00" is 00:30 UTC.
        assert!((ticks[0].0 - from).abs() < 1e-9);
        assert!((ticks[1].0 - day("2026-03-05T00:30Z")).abs() < 1e-9);
        assert!((ticks[4].0 - to).abs() < 1e-9);
        // The same day drawn in UTC: round UTC hours.
        let utc: Vec<String> = time_ticks(from, to, 5, 0)
            .into_iter()
            .map(|(_, label)| label)
            .collect();
        assert_eq!(utc, vec!["Mar 5", "06:00", "12:00", "18:00"]);
        assert!((time_ticks(from, to, 5, 0)[0].0 - day("2026-03-05T00:00Z")).abs() < 1e-9);
    }

    #[test]
    fn offsets_are_read_as_minutes() {
        for (text, minutes) in [
            ("Z", 0),
            ("+01:00", 60),
            ("-0500", -300),
            ("+05:30", 330),
            ("+09", 540),
            (" -03:30 ", -210),
        ] {
            assert_eq!(parse_offset(text), Some(minutes), "{text}");
        }
        for not_an_offset in [
            "", "01:00", "+1", "+1:00", "+01:0", "+24:00", "+01:60", "UTC", "+0100Z",
        ] {
            assert_eq!(parse_offset(not_an_offset), None, "{not_an_offset}");
        }

        assert_eq!(written_offset("2026-03-05T14:30+01:00"), 60);
        assert_eq!(written_offset("2026-03-05 14:30-0500"), -300);
        assert_eq!(written_offset("05.03.2026 14:30+05:30"), 330);
        for utc in [
            "2026-03-05T14:30Z",
            "2026-03-05T14:30",
            "2026-03-05",
            "5 Mar 2026",
        ] {
            assert_eq!(written_offset(utc), 0, "{utc}");
        }
    }

    #[test]
    fn parse_date_reads_named_months_dots_and_offsets() {
        let iso = parse_date("2026-03-05");
        for same_day in [
            "5 Mar 2026",
            "05 March 2026",
            "Mar 5, 2026",
            "march 5 2026",
            "05.03.2026",
        ] {
            assert_eq!(parse_date(same_day), iso, "{same_day}");
        }
        assert_eq!(parse_date("March 2026"), parse_date("2026-03-01"));
        assert_eq!(parse_date("Sept 2026"), parse_date("2026-09-01"));
        // Dotted dates take a time too.
        assert_eq!(
            parse_date("05.03.2026 14:30:15"),
            parse_date("2026-03-05T14:30:15")
        );
        // Offsets are applied: 14:30 at +01:00 is 13:30 UTC.
        assert_eq!(
            parse_date("2026-03-05T14:30:00+01:00"),
            parse_date("2026-03-05T13:30:00Z")
        );
        assert_eq!(
            parse_date("2026-03-05 23:30-0200"),
            parse_date("2026-03-06T01:30")
        );
        // Ambiguous or malformed: not read.
        for not_read in [
            "03/05/2026",
            "5/3/2026",
            "Ma 5 2026",
            "5 Foo 2026",
            "31.02.2026",
            "5.3.2026",
            "Mar 5",
            "Tuesday",
            "2026-03-05T14:30+1",
            "Mar 32, 2026",
        ] {
            assert_eq!(parse_date(not_read), None, "{not_read}");
        }
    }

    #[test]
    fn parse_date_with_follows_the_format_given() {
        let day = parse_date("2026-03-05");
        assert_eq!(parse_date_with("03/05/2026", "%m/%d/%Y"), day);
        assert_eq!(parse_date_with("5/3/2026", "%d/%m/%Y"), day);
        assert_eq!(parse_date_with("05-Mar-26", "%d-%b-%y"), day);
        assert_eq!(parse_date_with("20260305", "%Y%m%d"), day);
        assert_eq!(
            parse_date_with("05/03/2026 14:30", "%d/%m/%Y %H:%M"),
            parse_date("2026-03-05T14:30")
        );
        assert_eq!(
            parse_date_with("week 3 of 2026: 3%", "week %d of %Y: %m%%"),
            parse_date("2026-03-03")
        );
        for (text, format) in [
            ("03/05/2026", "%d-%m-%Y"),   // wrong separator
            ("03/05/2026 x", "%m/%d/%Y"), // left-over text
            ("31/02/2026", "%d/%m/%Y"),   // no such day
            ("03/05", "%m/%d"),           // no year
            ("03/05/2026", "%m/%d/%Q"),   // unknown stand-in
        ] {
            assert_eq!(parse_date_with(text, format), None, "{text} as {format}");
        }
    }
}
