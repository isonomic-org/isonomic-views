// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Calendar dates as days since 1970-01-01 (proleptic Gregorian, no time zone).

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
const DAYS: [&str; 7] = [
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];

pub const fn from_civil(y: i64, m: u32, d: u32) -> i64 {
    // Years too far out to be written are held, so the sums below cannot overflow.
    const FAR: i64 = 1 << 40;
    let y = if y > FAR {
        FAR
    } else if y < -FAR {
        -FAR
    } else {
        y
    };
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (m as i64 + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// The first and the last day a formula can make: 0001-01-01 and 9999-12-31, the years
/// `date(text)` reads.
pub const FIRST_DAY: i64 = from_civil(1, 1, 1);
pub const LAST_DAY: i64 = from_civil(9999, 12, 31);

/// `z` when it lies between [`FIRST_DAY`] and [`LAST_DAY`].
pub fn in_range(z: i64) -> Option<i64> {
    (FIRST_DAY..=LAST_DAY).contains(&z).then_some(z)
}

/// The day `n` days after `z` (a fraction cut toward zero), if it is in range. Never
/// overflows, whatever `z` and `n` are.
pub fn add_days(z: i64, n: f64) -> Option<i64> {
    let r = z as f64 + n.trunc();
    // Both bounds are far inside the range of `i64`, so the cast below cannot overflow. On a
    // host date far out of range (past 2^53 days) the sum may round off by some days.
    (r >= FIRST_DAY as f64 && r <= LAST_DAY as f64).then_some(r as i64)
}

/// Days from `a` to `b`, as a number. Never overflows.
pub fn days_between(a: i64, b: i64) -> f64 {
    b as f64 - a as f64
}

pub fn to_civil(z: i64) -> (i64, u32, u32) {
    // Days too far out to be a year anyone writes are held, so the sums below cannot overflow.
    let z = z.clamp(i64::MIN / 4, i64::MAX / 4) + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

pub fn days_in_month(y: i64, m: u32) -> u32 {
    match m {
        2 if (y % 4 == 0 && y % 100 != 0) || y % 400 == 0 => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// Parse `YYYY-MM-DD`: four, two and two digits. What follows the day, such as a time part
/// (`2024-01-05T10:00`), is ignored, unless it is another digit.
pub fn parse_iso(s: &str) -> Option<i64> {
    let b = s.trim().as_bytes();
    let digits =
        |r: std::ops::Range<usize>| b.get(r).is_some_and(|p| p.iter().all(u8::is_ascii_digit));
    let dash = |i: usize| b.get(i) == Some(&b'-');
    if !(digits(0..4) && dash(4) && digits(5..7) && dash(7) && digits(8..10)) {
        return None;
    }
    if b.get(10).is_some_and(u8::is_ascii_digit) {
        return None;
    }
    let num = |r: std::ops::Range<usize>| b[r].iter().fold(0, |n, d| n * 10 + u32::from(d - b'0'));
    let (y, m, d) = (i64::from(num(0..4)), num(5..7), num(8..10));
    if !(1..=12).contains(&m) || d == 0 || d > days_in_month(y, m) || !(1..=9999).contains(&y) {
        return None;
    }
    Some(from_civil(y, m, d))
}

/// Parse `YYYY-MM`: the year and the month of a month written without a day.
pub fn parse_month(s: &str) -> Option<(i64, u32)> {
    let (y, m) = s.trim().split_once('-')?;
    let digits = |p: &str, n: usize| p.len() == n && p.bytes().all(|b| b.is_ascii_digit());
    if !digits(y, 4) || !digits(m, 2) {
        return None;
    }
    let (y, m) = (y.parse().ok()?, m.parse().ok()?);
    ((1..=9999).contains(&y) && (1..=12).contains(&m)).then_some((y, m))
}

/// A month as text: `YYYY-MM`.
pub fn month_text(y: i64, m: u32) -> String {
    format!("{y:04}-{m:02}")
}

/// A day as a formula takes it from text: `YYYY-MM-DD`, or `YYYY-MM` for the first day of
/// that month.
pub fn parse_loose(s: &str) -> Option<i64> {
    parse_iso(s).or_else(|| parse_month(s).map(|(y, m)| from_civil(y, m, 1)))
}

pub fn iso(z: i64) -> String {
    let (y, m, d) = to_civil(z);
    format!("{y:04}-{m:02}-{d:02}")
}

/// 0 = Monday.
pub fn weekday(z: i64) -> u32 {
    (z.rem_euclid(7) + 3).rem_euclid(7) as u32
}

/// The day `n` months after `z` (a fraction cut toward zero), on the same day of the month or
/// the month's last day, if it is in range. Never overflows, whatever `z` and `n` are.
pub fn add_months(z: i64, n: f64) -> Option<i64> {
    let (y, m, d) = to_civil(in_range(z)?);
    // Ten thousand years of months: anything further is out of range anyway.
    let n = n.trunc();
    if n.is_nan() || n.abs() > 120_000.0 {
        return None;
    }
    let total = y * 12 + (m as i64 - 1) + n as i64;
    let (ny, nm) = (total.div_euclid(12), (total.rem_euclid(12) + 1) as u32);
    if !(1..=9999).contains(&ny) {
        return None;
    }
    in_range(from_civil(ny, nm, d.min(days_in_month(ny, nm))))
}

/// Format with tokens: yyyy, yy, MMMM, MMM, MM, M, dd, d, EEEE, EEE. Other text is literal.
pub fn format(z: i64, pattern: &str) -> String {
    let (y, m, d) = to_civil(z);
    let wd = weekday(z) as usize;
    let mut out = String::new();
    let mut rest = pattern;
    while !rest.is_empty() {
        let (tok, text): (usize, String) = if rest.starts_with("yyyy") {
            (4, format!("{y:04}"))
        } else if rest.starts_with("yy") {
            (2, format!("{:02}", y.rem_euclid(100)))
        } else if rest.starts_with("MMMM") {
            (4, MONTHS[m as usize - 1].into())
        } else if rest.starts_with("MMM") {
            (3, MONTHS[m as usize - 1][..3].into())
        } else if rest.starts_with("MM") {
            (2, format!("{m:02}"))
        } else if rest.starts_with('M') {
            (1, m.to_string())
        } else if rest.starts_with("dd") {
            (2, format!("{d:02}"))
        } else if rest.starts_with('d') {
            (1, d.to_string())
        } else if rest.starts_with("EEEE") {
            (4, DAYS[wd].into())
        } else if rest.starts_with("EEE") {
            (3, DAYS[wd][..3].into())
        } else {
            let ch = rest.chars().next().unwrap_or(' ');
            (ch.len_utf8(), ch.to_string())
        };
        out.push_str(&text);
        rest = &rest[tok..];
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn days_far_out_do_not_overflow() {
        for z in [i64::MIN, i64::MIN + 1, i64::MAX - 1, i64::MAX] {
            assert!(!iso(z).is_empty());
        }
    }

    #[test]
    fn arithmetic_far_out_gives_none_and_never_overflows() {
        let huge = [
            f64::MAX,
            -f64::MAX,
            1e19,
            -1e19,
            f64::INFINITY,
            f64::NAN,
            1e15,
        ];
        for z in [i64::MIN, -1, 0, 20_000, i64::MAX] {
            for n in huge {
                assert_eq!(add_days(z, n), None, "{z} {n}");
                assert_eq!(add_months(z, n), None, "{z} {n}");
            }
            assert!(weekday(z) < 7);
            assert!(days_between(i64::MIN, z).is_finite());
        }
        assert_eq!(add_days(LAST_DAY, 1.0), None);
        assert_eq!(add_days(FIRST_DAY, -1.0), None);
        assert_eq!(add_days(FIRST_DAY, 1.9), Some(FIRST_DAY + 1));
        assert_eq!(add_months(LAST_DAY, 1.0), None);
        assert_eq!(iso(FIRST_DAY), "0001-01-01");
        assert_eq!(iso(LAST_DAY), "9999-12-31");
        assert_eq!(weekday(i64::MAX), weekday(i64::MAX - 7));
        for y in [i64::MIN, i64::MAX] {
            for m in [0, 1, 12, 13, u32::MAX] {
                let _ = from_civil(y, m, u32::MAX);
            }
        }
    }

    #[test]
    fn round_trips() {
        for z in [-800_000, -1, 0, 1, 19_000, 20_000, 2_900_000] {
            let (y, m, d) = to_civil(z);
            assert_eq!(from_civil(y, m, d), z);
        }
        assert_eq!(iso(0), "1970-01-01");
        assert_eq!(
            parse_iso("2024-02-29").map(iso).as_deref(),
            Some("2024-02-29")
        );
        assert_eq!(parse_iso("2023-02-29"), None);
        assert_eq!(weekday(0), 3);
        assert_eq!(
            format(parse_iso("2026-11-14").unwrap(), "EEE, MMM d yyyy"),
            "Sat, Nov 14 2026"
        );
        assert_eq!(
            iso(add_months(parse_iso("2026-01-31").unwrap(), 1.0).unwrap()),
            "2026-02-28"
        );
    }
}
