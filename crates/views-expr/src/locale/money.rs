// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Money: the decimals of each ISO 4217 currency and the symbols readers know.

use super::{Locale, MISSING, numbers};

/// Codes whose minor unit is not a hundredth, by ISO 4217. Every other code has 2 decimals.
const MINOR: &[(&str, usize)] = &[
    ("BIF", 0),
    ("CLP", 0),
    ("DJF", 0),
    ("GNF", 0),
    ("ISK", 0),
    ("JPY", 0),
    ("KMF", 0),
    ("KRW", 0),
    ("PYG", 0),
    ("RWF", 0),
    ("UGX", 0),
    ("UYI", 0),
    ("VND", 0),
    ("VUV", 0),
    ("XAF", 0),
    ("XOF", 0),
    ("XPF", 0),
    ("BHD", 3),
    ("IQD", 3),
    ("JOD", 3),
    ("KWD", 3),
    ("LYD", 3),
    ("OMR", 3),
    ("TND", 3),
    ("CLF", 4),
    ("UYW", 4),
];

/// Symbols for codes, where no language of the reader writes its own.
const SYMBOLS: &[(&str, &str)] = &[
    ("USD", "$"),
    ("EUR", "€"),
    ("GBP", "£"),
    ("JPY", "¥"),
    ("INR", "₹"),
    ("CAD", "CA$"),
    ("AUD", "A$"),
    ("CHF", "CHF"),
    ("CNY", "CN¥"),
    ("KRW", "₩"),
    ("BRL", "R$"),
    ("MXN", "MX$"),
    ("HKD", "HK$"),
    ("NZD", "NZ$"),
    ("TWD", "NT$"),
    ("ILS", "₪"),
    ("VND", "₫"),
    ("PHP", "₱"),
];

/// The decimals of a currency's minor unit by its ISO 4217 code: 0 for `JPY`, 3 for
/// `KWD`, 2 for most and for a code that is not one.
pub fn minor_units(code: &str) -> usize {
    let code = code.trim().to_ascii_uppercase();
    MINOR
        .iter()
        .find(|(c, _)| *c == code)
        .map_or(2, |(_, d)| *d)
}

pub(crate) fn currency(loc: &Locale, n: f64, code: &str, decimals: Option<usize>) -> String {
    if n.is_nan() {
        return MISSING.into();
    }
    let code = code.trim().to_ascii_uppercase();
    let decimals = decimals.unwrap_or_else(|| minor_units(&code)).min(10);
    let sym = (loc.d.symbols.iter())
        .chain(SYMBOLS)
        .find(|(c, _)| *c == code)
        .map_or(code.as_str(), |(_, s)| s);
    let (body, zero) = numbers::body(loc, n.abs(), 0, decimals);
    let negative = n < 0.0 && !zero;
    // `positive;negative` where a negative amount has a pattern of its own.
    let pattern = match loc.d.currency.split_once(';') {
        Some((_, neg)) if negative => neg,
        Some((pos, _)) => pos,
        None => loc.d.currency,
    };
    // A symbol of letters next to the number is kept apart from it; a minus between them
    // keeps them apart already.
    let wordy = |c: Option<char>| c.is_some_and(char::is_alphabetic);
    let (sym_at, num_at) = (pattern.find('¤'), pattern.find('#'));
    let apart = |between: &str| {
        if negative {
            between.is_empty()
        } else {
            between.trim_matches('-').is_empty()
        }
    };
    let touching = match (sym_at, num_at) {
        (Some(s), Some(h)) if s < h => {
            apart(&pattern[s + '¤'.len_utf8()..h]) && wordy(sym.chars().last())
        }
        (Some(s), Some(h)) => apart(&pattern[h + 1..s]) && wordy(sym.chars().next()),
        _ => false,
    };
    let sym = match (touching, sym_at < num_at) {
        (true, true) => format!("{sym}{}", loc.d.space),
        (true, false) => format!("{}{sym}", loc.d.space),
        _ => sym.to_string(),
    };
    let minus = if negative { loc.d.minus } else { "" };
    // Piece by piece, so a `#` or a `-` in the symbol is written as it is.
    let mut out = String::new();
    for c in pattern.chars() {
        match c {
            '-' => out.push_str(minus),
            '¤' => out.push_str(&sym),
            '#' => out.push_str(&body),
            c => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decimals_follow_iso_4217() {
        assert_eq!(minor_units("jpy"), 0);
        assert_eq!(minor_units("KWD"), 3);
        assert_eq!(minor_units("CLF"), 4);
        assert_eq!(minor_units("EUR"), 2);
        assert_eq!(minor_units("nope"), 2);
        let en = Locale::english();
        assert_eq!(en.currency(1234.5, "KWD", None), "KWD 1,234.500");
        assert_eq!(en.currency(-1234.5, "chf", None), "-CHF 1,234.50");
        assert_eq!(en.currency(5.0, "VND", None), "₫5");
        assert_eq!(en.currency(f64::NAN, "USD", None), MISSING);
        let de = Locale::of("de");
        assert_eq!(de.currency(-1234.5, "EUR", None), "-1.234,50\u{a0}€");
        assert_eq!(de.currency(3.0, "XYZ", None), "3,00\u{a0}XYZ");
        assert_eq!(Locale::of("nl").currency(-5.5, "EUR", None), "€\u{a0}-5,50");
        assert_eq!(Locale::of("ja").currency(1234.0, "JPY", None), "￥1,234");
        let ch = Locale::of("de-CH");
        assert_eq!(ch.currency(5.0, "CHF", None), "CHF\u{a0}5.00");
        assert_eq!(ch.currency(-5.0, "CHF", None), "CHF-5.00");
        assert_eq!(ch.currency(-5.0, "EUR", None), "€-5.00");
        assert_eq!(ch.currency(-0.001, "CHF", None), "CHF\u{a0}0.00");
        // A code that is not one is written as it is, whatever it holds.
        assert_eq!(en.currency(5.0, "A#B", None), "A#B 5.00");
        assert_eq!(en.currency(-5.0, "-¤", None), "--¤5.00");
        assert_eq!(Locale::of("sv").currency(5.0, "SEK", None), "5,00\u{a0}kr");
        assert_eq!(Locale::of("en-CA").currency(5.0, "CAD", None), "$5.00");
        assert_eq!(Locale::of("en-CA").currency(5.0, "USD", None), "US$5.00");
    }
}
