// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Numbers, percents and compact numbers by a locale's marks.

use super::{Locale, MISSING};

/// Digits after the point in `n` as plain text writes it, up to 10.
pub(crate) fn visible_decimals(n: f64) -> usize {
    let s = crate::value::fmt_num(n);
    s.split_once('.').map_or(0, |(_, f)| f.len().min(10))
}

/// `abs` times `10^shift` with `decimals` digits, by the locale's marks, without a sign.
/// Also whether every digit shown is a zero, so a minus is left off.
pub(crate) fn body(loc: &Locale, abs: f64, shift: usize, decimals: usize) -> (String, bool) {
    if abs.is_infinite() {
        return ("\u{221e}".into(), false);
    }
    let s = crate::numbers::shifted(abs, shift, decimals);
    let zero = s.bytes().all(|b| b == b'0' || b == b'.');
    let (int, frac) = match s.split_once('.') {
        Some((i, f)) => (i, Some(f)),
        None => (s.as_str(), None),
    };
    let mut out = group(loc, int);
    if let Some(f) = frac {
        out.push_str(loc.d.decimal);
        out.push_str(f);
    }
    (out, zero)
}

/// Integer digits with the locale's group marks.
fn group(loc: &Locale, int: &str) -> String {
    let d = loc.d;
    let len = int.len();
    if len < 4 || len < 3 + d.min_group {
        return int.to_string();
    }
    // Where a mark goes, counted from the right: after 3, then every 3 (or every 2).
    let step = if d.indian { 2 } else { 3 };
    let mut out = String::new();
    for (i, ch) in int.chars().enumerate() {
        let from_right = len - i;
        if i > 0 && from_right >= 3 && (from_right - 3).is_multiple_of(step) {
            out.push_str(d.group);
        }
        out.push(ch);
    }
    out
}

/// The locale's minus before `body` when the number is negative and shows a digit.
pub(crate) fn signed(loc: &Locale, negative: bool, zero: bool, body: &str) -> String {
    if negative && !zero {
        format!("{}{body}", loc.d.minus)
    } else {
        body.to_string()
    }
}

pub(crate) fn number(loc: &Locale, n: f64, shift: usize, decimals: usize) -> String {
    if n.is_nan() {
        return MISSING.into();
    }
    let (b, zero) = body(loc, n.abs(), shift, decimals);
    signed(loc, n < 0.0, zero, &b)
}

pub(crate) fn percent(loc: &Locale, fraction: f64, decimals: usize) -> String {
    if fraction.is_nan() {
        return MISSING.into();
    }
    // The point moves in the text: `0.285` is `28.5` percent, a tie, not `28.499999999999996`.
    let (b, zero) = body(loc, fraction.abs(), 2, decimals);
    let shown = loc.d.percent.replace('#', &b);
    signed(loc, fraction < 0.0, zero, &shown)
}

/// `1234` → `1.2K`. The unit is the one of the rounded value, so `999999` is `1M`, not
/// `1000K`. Spelt out, the unit takes the plural form of the number before it.
pub(crate) fn compact(loc: &Locale, n: f64, long: bool) -> String {
    if n.is_nan() {
        return MISSING.into();
    }
    if n.is_infinite() {
        return number(loc, n, 0, 0);
    }
    let units = if long {
        loc.d.compact_long
    } else {
        loc.d.compact
    };
    let at = |i: Option<usize>| i.map_or(1.0, |i| 10f64.powi(units[i].0));
    let mut i = units.iter().rposition(|(p, _)| n.abs() >= 10f64.powi(*p));
    let mut v = crate::numbers::round_to(n / at(i), 1);
    // A value that rounds up to the next unit is written in it.
    let next = i.map_or(0, |i| i + 1);
    if next < units.len() && v.abs() * at(i) >= 10f64.powi(units[next].0) {
        i = Some(next);
        v = crate::numbers::round_to(n / at(i), 1);
    }
    let decimals = usize::from(v.fract() != 0.0);
    let shown = number(loc, v, 0, decimals);
    match i {
        // As a compact number writes them, four digits are never grouped.
        None if v.abs() < 10_000.0 => shown.replace(loc.d.group, ""),
        None => shown,
        Some(i) => {
            let unit = loc.d.plural.pick(units[i].1, v, decimals);
            format!("{shown}{unit}")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marks_and_groups_follow_the_locale() {
        let (en, de, fr, es, hi) = (
            Locale::english(),
            Locale::of("de"),
            Locale::of("fr"),
            Locale::of("es"),
            Locale::of("hi"),
        );
        assert_eq!(en.number(1_234_567.891, 2), "1,234,567.89");
        assert_eq!(de.number(1_234_567.891, 2), "1.234.567,89");
        assert_eq!(fr.number(1_234.5, 1), "1\u{202f}234,5");
        assert_eq!(es.number(1234.0, 0), "1234");
        assert_eq!(es.number(12_345.0, 0), "12.345");
        assert_eq!(hi.number(12_345_678.0, 0), "1,23,45,678");
        assert_eq!(hi.number(1000.0, 0), "1,000");
        assert_eq!(en.number(-0.001, 2), "0.00");
        assert_eq!(en.number(f64::NAN, 2), MISSING);
        assert_eq!(Locale::of("sv").number(-5.0, 0), "\u{2212}5");
        assert_eq!(de.percent(0.256, 1), "25,6\u{a0}%");
        assert_eq!(Locale::of("tr").percent(-0.25, 0), "-%25");
        assert_eq!(en.compact(1234.0), "1.2K");
        assert_eq!(en.compact_long(1234.0), "1.2 thousand");
        assert_eq!(de.compact(2_500_000.0), "2,5\u{a0}Mio.");
        assert_eq!(de.compact_long(1_000_000.0), "1 Million");
        assert_eq!(de.compact_long(2_000_000.0), "2 Millionen");
        assert_eq!(Locale::of("ja").compact(12_345.0), "1.2万");
        assert_eq!(Locale::of("ru").compact_long(5_000.0), "5 тысяч");
        assert_eq!(en.compact(999_999.0), "1M");
        assert_eq!(en.compact(12.34), "12.3");
        assert_eq!(Locale::of("it").compact(1234.0), "1234");
        assert_eq!(Locale::of("it").compact(12_345.0), "12.345");
        assert_eq!(Locale::of("de").compact(-1234.0), "-1234");
        assert_eq!(visible_decimals(1.25), 2);
        assert_eq!(visible_decimals(3.0), 0);
        assert_eq!(visible_decimals(0.1 + 0.2), 1);
    }
}
