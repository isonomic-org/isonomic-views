// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Date and time patterns: `yyyy MMMM d`, `HH:mm`, and text in single quotes kept as it is.

use super::Locale;

/// Which tokens a pattern reads; every other letter is kept as it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Tokens {
    /// yyyy yy MMMM MMM MM M dd d EEEE EEE.
    Date,
    /// HH H hh h mm ss a.
    Time,
    /// Both, and the zone: z (`GMT+1`), zzzz (the zone's name), xxx (`+01:00`).
    DateTime,
}

/// What a pattern writes: a day, a time of day in seconds, and the zone they are in.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Fields<'a> {
    pub day: i64,
    pub seconds: u32,
    /// The offset from UTC in seconds.
    pub offset: i32,
    /// The zone's name as the host gives it.
    pub zone: Option<&'a str>,
}

impl Fields<'_> {
    pub(crate) fn day(day: i64) -> Self {
        Fields {
            day,
            ..Fields::default()
        }
    }
}

const DATE: &[&str] = &[
    "yyyy", "yy", "MMMM", "MMM", "MM", "M", "dd", "d", "EEEE", "EEE",
];
const TIME: &[&str] = &["HH", "H", "hh", "h", "mm", "ss", "a"];
const ZONE: &[&str] = &["zzzz", "z", "xxx"];

/// The token `rest` starts with, of those `tokens` reads.
fn token(rest: &str, tokens: Tokens) -> Option<&'static str> {
    let sets: &[&[&str]] = match tokens {
        Tokens::Date => &[DATE],
        Tokens::Time => &[TIME],
        Tokens::DateTime => &[DATE, TIME, ZONE],
    };
    sets.iter()
        .flat_map(|s| s.iter())
        .find(|t| rest.starts_with(**t))
        .copied()
}

/// The pieces of a pattern: tokens, and literal text with quotes taken out. `''` is one
/// quote, and a quote that is never closed is kept as it is.
fn pieces(pattern: &str, tokens: Tokens) -> Vec<(bool, String)> {
    let mut out: Vec<(bool, String)> = Vec::new();
    let lit = |out: &mut Vec<(bool, String)>, s: &str| match out.last_mut() {
        Some((false, t)) => t.push_str(s),
        _ => out.push((false, s.to_string())),
    };
    let mut rest = pattern;
    while let Some(ch) = rest.chars().next() {
        if let Some(t) = token(rest, tokens) {
            out.push((true, t.to_string()));
            rest = &rest[t.len()..];
        } else if let Some(after) = rest.strip_prefix("''") {
            lit(&mut out, "'");
            rest = after;
        } else if let Some(end) = (ch == '\'').then(|| rest[1..].find('\'')).flatten() {
            lit(&mut out, &rest[1..=end]);
            rest = &rest[end + 2..];
        } else {
            lit(&mut out, &rest[..ch.len_utf8()]);
            rest = &rest[ch.len_utf8()..];
        }
    }
    out
}

fn nth(list: &'static str, i: usize) -> &'static str {
    list.split('|').nth(i).unwrap_or("")
}

/// `+01:00`: the offset as hours and minutes.
fn offset_text(offset: i32) -> String {
    let sign = if offset < 0 { '-' } else { '+' };
    let m = offset.unsigned_abs() / 60;
    format!("{sign}{:02}:{:02}", m / 60, m % 60)
}

/// `GMT`, `GMT+1` or `GMT+5:30`.
pub(crate) fn gmt(offset: i32) -> String {
    let m = offset.unsigned_abs() / 60;
    if m == 0 {
        return "GMT".into();
    }
    let sign = if offset < 0 { '-' } else { '+' };
    match m % 60 {
        0 => format!("GMT{sign}{}", m / 60),
        r => format!("GMT{sign}{}:{r:02}", m / 60),
    }
}

pub(crate) fn render(loc: &Locale, pattern: &str, tokens: Tokens, f: &Fields<'_>) -> String {
    let d = loc.d;
    let parts = pieces(pattern, tokens);
    // A month next to a day takes the form a date writes (`14 марта`).
    let with_day = parts.iter().any(|(t, s)| *t && (s == "d" || s == "dd"));
    let (months, months_short) = if with_day {
        (
            d.months_of.unwrap_or(d.months),
            d.months_short_of.unwrap_or(d.months_short),
        )
    } else {
        (d.months, d.months_short)
    };
    let (y, m, day) = crate::date::to_civil(f.day);
    let mi = m as usize - 1;
    let wd = crate::date::weekday(f.day) as usize;
    let (h, min, s) = (f.seconds / 3600 % 24, f.seconds / 60 % 60, f.seconds % 60);
    let h12 = if h % 12 == 0 { 12 } else { h % 12 };
    let mut out = String::new();
    for (is_token, p) in parts {
        if !is_token {
            out.push_str(&p);
            continue;
        }
        let text = match p.as_str() {
            "yyyy" => format!("{y:04}"),
            "yy" => format!("{:02}", y.rem_euclid(100)),
            "MMMM" => nth(months, mi).into(),
            "MMM" => nth(months_short, mi).into(),
            "MM" => format!("{m:02}"),
            "M" => m.to_string(),
            "dd" => format!("{day:02}"),
            "d" => day.to_string(),
            "EEEE" => nth(d.days, wd).into(),
            "EEE" => nth(d.days_short, wd).into(),
            "HH" => format!("{h:02}"),
            "H" => h.to_string(),
            "hh" => format!("{h12:02}"),
            "h" => h12.to_string(),
            "mm" => format!("{min:02}"),
            "ss" => format!("{s:02}"),
            "a" => if h < 12 { d.am } else { d.pm }.into(),
            "z" => gmt(f.offset),
            "zzzz" => f.zone.map_or_else(|| gmt(f.offset), str::to_string),
            _ => offset_text(f.offset),
        };
        out.push_str(&text);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quotes_keep_text_and_tokens_follow_the_set() {
        let day = crate::date::parse_iso("2027-03-14").unwrap_or_default();
        let f = Fields {
            day,
            seconds: 9 * 3600 + 5 * 60,
            offset: 3600,
            zone: None,
        };
        let en = Locale::english();
        let r = |p: &str, t| render(&en, p, t, &f);
        assert_eq!(r("d 'de' MMMM", Tokens::Date), "14 de March");
        assert_eq!(r("MMM ''yy", Tokens::Date), "Mar '27");
        assert_eq!(r("MMM 'yy", Tokens::Date), "Mar '27");
        assert_eq!(r("é 'x", Tokens::Date), "é 'x");
        assert_eq!(r("h:mm a", Tokens::Date), "h:mm a");
        assert_eq!(r("h:mm a z", Tokens::DateTime), "9:05 AM GMT+1");
        assert_eq!(r("HH:mm xxx", Tokens::DateTime), "09:05 +01:00");
        assert_eq!(gmt(19_800), "GMT+5:30");
        assert_eq!(gmt(-18_000), "GMT-5");
        let ru = Locale::of("ru");
        assert_eq!(
            render(&ru, "d MMMM", Tokens::Date, &f),
            "14 марта",
            "a month with a day"
        );
        assert_eq!(render(&ru, "LLLL MMMM", Tokens::Date, &f), "LLLL март");
    }
}
