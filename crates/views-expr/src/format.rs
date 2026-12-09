// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Number formatting. Fixed to English conventions in this milestone.

/// `1234567.891` with 2 decimals → `1,234,567.89`.
pub fn grouped(n: f64, decimals: usize) -> String {
    group(n, 0, decimals)
}

/// [`grouped`] of `n` times `10^shift`.
fn group(n: f64, shift: usize, decimals: usize) -> String {
    if !n.is_finite() {
        return crate::value::fmt_num(n);
    }
    let decimals = decimals.min(10);
    let s = crate::numbers::shifted(n.abs(), shift, decimals);
    let (int, frac) = match s.split_once('.') {
        Some((i, f)) => (i, Some(f)),
        None => (s.as_str(), None),
    };
    let mut out = String::new();
    for (i, ch) in int.chars().enumerate() {
        if i > 0 && (int.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    if let Some(f) = frac {
        out.push('.');
        out.push_str(f);
    }
    let zero = out.chars().all(|c| c == '0' || c == '.' || c == ',');
    if n < 0.0 && !zero {
        format!("-{out}")
    } else {
        out
    }
}

pub fn currency(n: f64, code: &str, decimals: Option<usize>) -> String {
    let code = code.to_ascii_uppercase();
    let (sym, default_dec) = match code.as_str() {
        "USD" => ("$", 2),
        "CAD" => ("CA$", 2),
        "AUD" => ("A$", 2),
        "EUR" => ("€", 2),
        "GBP" => ("£", 2),
        "JPY" => ("¥", 0),
        "INR" => ("₹", 2),
        "CHF" => ("CHF ", 2),
        _ => ("", 2),
    };
    let body = grouped(n.abs(), decimals.unwrap_or(default_dec));
    let shown = n.is_infinite() || body.chars().any(|c| c.is_ascii_digit() && c != '0');
    let sign = if n < 0.0 && shown { "-" } else { "" };
    if sym.is_empty() {
        format!("{sign}{code} {body}")
    } else {
        format!("{sign}{sym}{body}")
    }
}

/// `0.256` → `25.6%` with 1 decimal.
pub fn percent(fraction: f64, decimals: usize) -> String {
    // The point moves in the text: `0.285` is `28.5` percent, a tie, not `28.499999999999996`.
    format!("{}%", group(fraction, 2, decimals))
}

/// `1234` → `1.2K`, `2500000` → `2.5M`. The unit is the one of the rounded value, so
/// `999999` is `1M`, not `1000K`.
pub fn compact(n: f64) -> String {
    const UNITS: [(f64, &str); 5] = [(1.0, ""), (1e3, "K"), (1e6, "M"), (1e9, "B"), (1e12, "T")];
    if !n.is_finite() {
        return crate::value::fmt_num(n);
    }
    let mut i = UNITS.iter().rposition(|(u, _)| n.abs() >= *u).unwrap_or(0);
    let mut v = crate::numbers::round_to(n / UNITS[i].0, 1);
    if v.abs() >= 1000.0 && i + 1 < UNITS.len() {
        i += 1;
        v = crate::numbers::round_to(n / UNITS[i].0, 1);
    }
    format!("{}{}", crate::value::fmt_num(v), UNITS[i].1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats() {
        assert_eq!(grouped(1_234_567.891, 2), "1,234,567.89");
        assert_eq!(grouped(-1000.0, 0), "-1,000");
        assert_eq!(grouped(-0.001, 2), "0.00");
        assert_eq!(currency(14_700.0, "usd", None), "$14,700.00");
        assert_eq!(currency(-5.5, "EUR", Some(1)), "-€5.5");
        assert_eq!(currency(3.0, "XYZ", Some(0)), "XYZ 3");
        assert_eq!(percent(0.256, 1), "25.6%");
        assert_eq!(compact(1234.0), "1.2K");
        assert_eq!(compact(2_000_000.0), "2M");
        assert_eq!(compact(12.34), "12.3");
        assert_eq!(compact(999_999.0), "1M");
        assert_eq!(compact(-999_999.0), "-1M");
        assert_eq!(compact(999.96), "1K");
        assert_eq!(compact(f64::NEG_INFINITY), "-∞");
        assert_eq!(currency(f64::NEG_INFINITY, "USD", None), "-$∞");
        assert_eq!(grouped(-2.5, 0), "-3");
        assert_eq!(percent(0.0625, 1), "6.3%");
    }
}
