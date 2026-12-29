// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Relative time: `3 minutes ago`, `in 2 days`.

use super::Locale;

/// A language's words for relative time. Units hold their forms separated by `|` in plural
/// order: second, minute, hour, day, week, month, year.
#[derive(Debug)]
pub(crate) struct Words {
    /// `{}` is the amount with its unit.
    pub past: &'static str,
    pub future: &'static str,
    pub now: &'static str,
    pub today: &'static str,
    pub units: [&'static str; 7],
}

/// Seconds in each unit; a month and a year are counted as 30 and 365 days.
const SIZES: [f64; 7] = [
    1.0,
    60.0,
    3600.0,
    86_400.0,
    604_800.0,
    2_592_000.0,
    31_536_000.0,
];

/// The time `seconds` from now (negative: in the past) in the largest whole unit, rounded
/// toward zero: `3 minutes ago`. Under a second is now. With `days`, the unit is a day at
/// least and 0 days is today.
pub(crate) fn relative(loc: &Locale, seconds: f64, days: bool) -> String {
    let w = loc.words();
    let first = usize::from(days) * 3;
    let size = seconds.abs();
    if !size.is_finite() || size < SIZES[first] {
        return if days { w.today } else { w.now }.into();
    }
    let unit = (first..SIZES.len())
        .rev()
        .find(|i| size >= SIZES[*i])
        .unwrap_or(first);
    let n = (size / SIZES[unit]).floor();
    let word = loc.d.plural.pick(w.units[unit], n, 0);
    let amount = format!("{} {word}", loc.number(n, 0));
    let shape = if seconds < 0.0 { w.past } else { w.future };
    shape.replace("{}", &amount)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn amounts_take_the_largest_unit_and_its_form() {
        let en = Locale::english();
        assert_eq!(relative(&en, -180.0, false), "3 minutes ago");
        assert_eq!(relative(&en, 59.0, false), "in 59 seconds");
        assert_eq!(relative(&en, -3600.0, false), "1 hour ago");
        assert_eq!(relative(&en, 0.4, false), "now");
        assert_eq!(relative(&en, 0.0, true), "today");
        assert_eq!(relative(&en, -86_400.0 * 2.0, true), "2 days ago");
        assert_eq!(relative(&en, 86_400.0 * 400.0, true), "in 1 year");
        assert_eq!(relative(&en, f64::NAN, false), "now");
        let ru = Locale::of("ru");
        assert_eq!(relative(&ru, -180.0, false), "3 минуты назад");
        assert_eq!(relative(&ru, -300.0, false), "5 минут назад");
        assert_eq!(relative(&Locale::of("de"), 172_800.0, false), "in 2 Tagen");
        assert_eq!(relative(&Locale::of("ja"), -180.0, false), "3 分前");
    }
}
