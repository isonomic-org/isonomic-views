// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Number formatting by English conventions, for callers without a reader's locale. The
//! rules are those of [`Locale`](crate::Locale), which writes them in other languages too.

use crate::Locale;

/// `1234567.891` with 2 decimals → `1,234,567.89`. A number that is none (NaN) is an em
/// dash.
pub fn grouped(n: f64, decimals: usize) -> String {
    Locale::english().number(n, decimals)
}

/// Money in the currency of an ISO 4217 code: `$14,700.00`, `¥5`, `KWD 1.500`.
pub fn currency(n: f64, code: &str, decimals: Option<usize>) -> String {
    Locale::english().currency(n, code, decimals)
}

/// `0.256` → `25.6%` with 1 decimal.
pub fn percent(fraction: f64, decimals: usize) -> String {
    Locale::english().percent(fraction, decimals)
}

/// `1234` → `1.2K`, `2500000` → `2.5M`. The unit is the one of the rounded value, so
/// `999999` is `1M`, not `1000K`.
pub fn compact(n: f64) -> String {
    Locale::english().compact(n)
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
        assert_eq!(grouped(f64::NAN, 0), "\u{2014}");
    }
}
