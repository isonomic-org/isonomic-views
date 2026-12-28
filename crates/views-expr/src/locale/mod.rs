// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Number, money, date and plural conventions by language. The tables are small and built
//! in: a locale the engine has no data for is shown by English conventions. Calendars other
//! than the Gregorian are out of scope.

mod data;
mod data_east;
mod data_west;
mod money;
mod numbers;
mod pattern;
pub(crate) mod plural;
mod relative;

pub use money::minor_units;
pub(crate) use pattern::{Fields, Tokens};
pub use plural::Plural;
pub(crate) use relative::relative;

/// The scope name formulas read the reader's locale from: a language tag such as `de-CH`,
/// which the runtime fills from the host. A view cannot write this name.
pub const LOCALE: &str = "$locale";

/// The text a format shows for a missing value: an em dash.
pub const MISSING: &str = "\u{2014}";

/// One language's conventions. Entries for a region start from their language's.
#[derive(Debug)]
pub(crate) struct Data {
    /// The tag it answers to, lower case: `de` or `de-ch`.
    pub tag: &'static str,
    pub decimal: &'static str,
    pub group: &'static str,
    pub minus: &'static str,
    /// Digits before the first group mark: 1 writes `1,000`, 2 writes `1000` but `10 000`.
    pub min_group: usize,
    /// Groups of two after the first three: `12,34,567`.
    pub indian: bool,
    /// `#` is the number: `#%`, `# %` or `%#`.
    pub percent: &'static str,
    /// `¤` is the symbol, `#` the number and `-` where a minus goes; `positive;negative`
    /// when a negative amount is written another way.
    pub currency: &'static str,
    /// What stands between a symbol made of letters and the number next to it.
    pub space: &'static str,
    /// Symbols this language writes for some codes, before the common ones.
    pub symbols: &'static [(&'static str, &'static str)],
    /// The powers of ten that get a short unit, and the unit written after the number.
    pub compact: &'static [(i32, &'static str)],
    /// The same powers spelt out, forms separated by `|` in plural order.
    pub compact_long: &'static [(i32, &'static str)],
    pub plural: plural::Rule,
    /// Twelve names, separated by `|`.
    pub months: &'static str,
    pub months_short: &'static str,
    /// The names as a date with a day writes them (`14 марта`), when they differ.
    pub months_of: Option<&'static str>,
    /// The short names as a date with a day writes them (`14 мая`), when they differ.
    pub months_short_of: Option<&'static str>,
    /// Seven names from Monday, separated by `|`.
    pub days: &'static str,
    pub days_short: &'static str,
    pub am: &'static str,
    pub pm: &'static str,
    /// Date patterns: short, medium, long, full.
    pub dates: [&'static str; 4],
    /// A day of a month without the year: `Mar 14`.
    pub month_day: &'static str,
    /// A month of a year, as a calendar's title writes it: `March 2027`.
    pub year_month: &'static str,
    /// Time patterns: without and with seconds.
    pub times: [&'static str; 2],
    /// Between the date and the time of a date-time.
    pub at: &'static str,
    pub relative: relative::Words,
}

/// A reader's locale: the conventions numbers, money, dates and plurals are written by.
/// Make one with [`Locale::of`]; a tag the engine has no data for gives English.
#[derive(Clone, Copy, Debug)]
pub struct Locale {
    pub(crate) d: &'static Data,
    /// The language's plural rule, which a language without data has too.
    rule: plural::Rule,
}

impl Default for Locale {
    fn default() -> Self {
        Locale::english()
    }
}

impl PartialEq for Locale {
    fn eq(&self, other: &Self) -> bool {
        self.d.tag == other.d.tag && self.rule == other.rule
    }
}

impl Locale {
    /// English, as written in the United States: the fallback for every other tag.
    pub fn english() -> Locale {
        Locale {
            d: &data_west::EN,
            rule: data_west::EN.plural,
        }
    }

    /// The locale of a language tag such as `de`, `pt-BR`, `zh-Hant-TW` or `fr_CA.UTF-8`.
    /// The region's own conventions win where the engine has them, then the language's;
    /// a language it has no data for is English.
    pub fn of(tag: &str) -> Locale {
        Locale::find(tag).unwrap_or_else(|| {
            let lang = tag.trim().split(['-', '_', '.', '@']).next().unwrap_or("");
            Locale {
                rule: plural::Rule::of_language(&lang.to_ascii_lowercase()),
                ..Locale::english()
            }
        })
    }

    /// The locale of `tag` when the engine has data for its language.
    pub fn find(tag: &str) -> Option<Locale> {
        let tag = tag.split(['.', '@']).next().unwrap_or("");
        let tag = tag.trim().replace('_', "-").to_ascii_lowercase();
        let mut parts = tag.split('-');
        let lang = parts.next().filter(|l| !l.is_empty())?;
        let rest: Vec<&str> = parts.collect();
        // The region is the first subtag of two letters or three digits; a script is skipped.
        let region = rest.iter().copied().find(|p| {
            (p.len() == 2 && p.bytes().all(|b| b.is_ascii_alphabetic()))
                || (p.len() == 3 && p.bytes().all(|b| b.is_ascii_digit()))
        });
        // Chinese in traditional characters has no data yet: written in English, not in the
        // simplified characters.
        let traditional = rest.contains(&"hant") || matches!(region, Some("tw" | "hk" | "mo"));
        if lang == "zh" && traditional && !rest.contains(&"hans") {
            return None;
        }
        let full = region.map(|r| format!("{lang}-{r}"));
        let by = |t: &str| data::ALL.iter().find(|d| d.tag == t).copied();
        let alias = |t: &str| {
            data::ALIASES
                .iter()
                .find(|(a, _)| *a == t)
                .and_then(|(_, to)| by(to))
        };
        full.as_deref()
            .and_then(|f| by(f).or_else(|| alias(f)))
            .or_else(|| by(lang))
            .map(|d| Locale { d, rule: d.plural })
    }

    /// The tag of the data used, lower case: `de-ch`, or `en` for a tag without data.
    pub fn tag(&self) -> &'static str {
        self.d.tag
    }

    /// The language of the data used: `de` for `de-ch`.
    pub fn language(&self) -> &'static str {
        self.d.tag.split('-').next().unwrap_or("en")
    }

    /// The plural category of `n` as written in full (its shortest decimal text).
    pub fn plural(&self, n: f64) -> Plural {
        self.rule.of(n, numbers::visible_decimals(n))
    }

    /// The plural category of `n` written with `decimals` digits after the point.
    pub fn plural_with(&self, n: f64, decimals: usize) -> Plural {
        self.rule.of(n, decimals)
    }

    /// The categories this language uses, `other` last.
    pub fn plural_categories(&self) -> &'static [Plural] {
        self.rule.categories()
    }

    /// `n` with group marks and `decimals` digits after the decimal mark. A number that is
    /// none (NaN) is an em dash.
    pub fn number(&self, n: f64, decimals: usize) -> String {
        numbers::number(self, n, 0, decimals.min(10))
    }

    /// `n` written in full, with as many decimals as it has (up to 10) and group marks.
    pub fn number_full(&self, n: f64) -> String {
        self.number(n, numbers::visible_decimals(n))
    }

    /// `n` as money in the currency of an ISO 4217 code, with that currency's number of
    /// decimals unless `decimals` says otherwise.
    pub fn currency(&self, n: f64, code: &str, decimals: Option<usize>) -> String {
        money::currency(self, n, code, decimals)
    }

    /// A fraction as a percent: `0.256` with 1 decimal is `25.6%`.
    pub fn percent(&self, fraction: f64, decimals: usize) -> String {
        numbers::percent(self, fraction, decimals.min(10))
    }

    /// `1234` as `1.2K`: one decimal at most and the unit of the rounded value.
    pub fn compact(&self, n: f64) -> String {
        numbers::compact(self, n, false)
    }

    /// [`Locale::compact`] with the unit spelt out, as it is read aloud: `1.2 thousand`.
    pub fn compact_long(&self, n: f64) -> String {
        numbers::compact(self, n, true)
    }

    /// A date (days since 1970-01-01) by a pattern of date tokens, or by one of the styles
    /// `short`, `medium`, `long` and `full`.
    pub fn date(&self, day: i64, pattern: &str) -> String {
        let pattern = self.date_style(pattern).unwrap_or(pattern);
        pattern::render(self, pattern, Tokens::Date, &Fields::day(day))
    }

    /// A day of the month without its year, as a chart's axis writes it: `Mar 14`.
    pub fn month_day(&self, day: i64) -> String {
        self.date(day, self.d.month_day)
    }

    /// The month `m` (1 to 12) of year `y`, as a calendar's title writes it: `March 2027`,
    /// `2027年3月`.
    pub fn year_month(&self, y: i64, m: u32) -> String {
        self.date(crate::date::from_civil(y, m, 1), self.d.year_month)
    }

    /// The pattern of a date style, if `name` is one.
    pub(crate) fn date_style(&self, name: &str) -> Option<&'static str> {
        let i = ["short", "medium", "long", "full"]
            .iter()
            .position(|s| *s == name.trim())?;
        Some(self.d.dates[i])
    }

    /// The pattern of a time style: `short` without seconds, `medium` with.
    pub(crate) fn time_style(&self, name: &str) -> Option<&'static str> {
        match name.trim() {
            "short" => Some(self.d.times[0]),
            "medium" | "long" | "full" => Some(self.d.times[1]),
            _ => None,
        }
    }

    /// The pattern of a date-time style; the long and full ones name the zone.
    pub(crate) fn date_time_style(&self, name: &str) -> Option<String> {
        let d = &self.d;
        let (date, time, zone) = match name.trim() {
            "short" => (d.dates[0], d.times[0], ""),
            "medium" => (d.dates[1], d.times[0], ""),
            "long" => (d.dates[2], d.times[0], " z"),
            "full" => (d.dates[3], d.times[0], " zzzz"),
            _ => return None,
        };
        Some(format!("{date}{}{time}{zone}", d.at))
    }

    /// The pattern of the time of day this locale writes, without seconds.
    pub fn time_pattern(&self) -> &'static str {
        self.d.times[0]
    }

    pub(crate) fn render(&self, pattern: &str, tokens: Tokens, f: &Fields<'_>) -> String {
        pattern::render(self, pattern, tokens, f)
    }

    pub(crate) fn words(&self) -> &'static relative::Words {
        &self.d.relative
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tags_find_their_data_or_english() {
        assert_eq!(Locale::of("de-DE").tag(), "de");
        assert_eq!(Locale::of("de_CH.UTF-8").tag(), "de-ch");
        assert_eq!(Locale::of("zh-Hans-CN").tag(), "zh");
        assert_eq!(Locale::of("zh-Hant-TW").tag(), "en");
        assert_eq!(Locale::of("zh-TW").tag(), "en");
        assert_eq!(Locale::of("zh_HK").tag(), "en");
        assert_eq!(Locale::of("zh-Hant").tag(), "en");
        assert_eq!(Locale::of("zh-Hans-HK").tag(), "zh");
        assert_eq!(Locale::of("zh-Hant-TW").plural(2.0), Plural::Other);
        assert_eq!(Locale::of("es-419").tag(), "es-mx");
        assert_eq!(Locale::of("xx").tag(), "en");
        assert_eq!(Locale::of("").tag(), "en");
        assert_eq!(Locale::of("-").tag(), "en");
        assert!(Locale::find("tlh").is_none());
        assert_eq!(Locale::of("pt").language(), "pt");
        for d in data::ALL {
            assert_eq!(d.months.split('|').count(), 12, "{}", d.tag);
            assert_eq!(d.months_short.split('|').count(), 12, "{}", d.tag);
            assert_eq!(d.days.split('|').count(), 7, "{}", d.tag);
            assert_eq!(d.days_short.split('|').count(), 7, "{}", d.tag);
            if let Some(m) = d.months_short_of {
                assert_eq!(m.split('|').count(), 12, "{}", d.tag);
            }
            if let Some(m) = d.months_of {
                assert_eq!(m.split('|').count(), 12, "{}", d.tag);
            }
            assert_eq!(Locale::of(d.tag).tag(), d.tag);
        }
    }
}
