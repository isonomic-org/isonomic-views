// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Plural categories by the cardinal rules of the Unicode CLDR, for the languages the engine
//! has data for.

/// The plural category of a number in a language. More may be named, so a `match` needs a
/// `_` arm.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Plural {
    Zero,
    One,
    Two,
    Few,
    Many,
    Other,
}

impl Plural {
    /// The category's name as a view writes it in a `plural` record: `one`, `few`, `other`.
    pub fn name(self) -> &'static str {
        match self {
            Plural::Zero => "zero",
            Plural::One => "one",
            Plural::Two => "two",
            Plural::Few => "few",
            Plural::Many => "many",
            Plural::Other => "other",
        }
    }
}

/// A language's rule.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Rule {
    /// One for 1 written without decimals (English, German, Dutch, Swedish).
    OneInteger,
    /// One for the number 1, also written 1.0 (Turkish).
    OneExact,
    /// One for 0 and 1 and the numbers between, many for whole millions (French,
    /// Portuguese of Brazil): `1 000 000 de fichiers`.
    French,
    /// One for the number 1, many for whole millions (Spanish).
    Spanish,
    /// One for 1 written without decimals, many for whole millions (Italian, Portuguese of
    /// Portugal).
    Italian,
    /// One for 0 and for 1 (Hindi).
    Hindi,
    /// One, few and many by the last digits (Russian, Ukrainian).
    EastSlavic,
    /// One, few and many by the last digits, 1 alone being one (Polish).
    Polish,
    /// Zero, one, two, few and many (Arabic).
    Arabic,
    /// No plural forms (Japanese, Chinese, Korean).
    None,
}

impl Rule {
    /// The categories a language uses, in the order a list of forms gives them.
    pub(crate) fn categories(self) -> &'static [Plural] {
        match self {
            Rule::EastSlavic | Rule::Polish => {
                &[Plural::One, Plural::Few, Plural::Many, Plural::Other]
            }
            Rule::French | Rule::Spanish | Rule::Italian => {
                &[Plural::One, Plural::Many, Plural::Other]
            }
            Rule::Arabic => &[
                Plural::Zero,
                Plural::One,
                Plural::Two,
                Plural::Few,
                Plural::Many,
                Plural::Other,
            ],
            Rule::None => &[Plural::Other],
            _ => &[Plural::One, Plural::Other],
        }
    }

    /// The rule of a language by its code, for a language the engine has no other data for;
    /// English's for one it does not know.
    pub(crate) fn of_language(lang: &str) -> Rule {
        match lang {
            "ar" => Rule::Arabic,
            "uk" | "be" => Rule::EastSlavic,
            "ja" | "zh" | "ko" | "th" | "vi" | "id" | "ms" | "lo" | "my" => Rule::None,
            "fr" | "pt" => Rule::French,
            "es" | "ca" | "gl" => Rule::Spanish,
            "it" => Rule::Italian,
            "tr" | "el" | "hu" | "bg" => Rule::OneExact,
            "hi" | "bn" | "gu" | "kn" | "mr" | "fa" | "am" | "zu" => Rule::Hindi,
            "pl" => Rule::Polish,
            _ => Rule::OneInteger,
        }
    }

    /// The category of `n` written with `v` digits after the point.
    pub(crate) fn of(self, n: f64, v: usize) -> Plural {
        if !n.is_finite() {
            return Plural::Other;
        }
        let n = n.abs();
        // The integer digits; the rules only look at the last few.
        let i = (n.trunc() % 1e6) as u64;
        let whole = v == 0;
        let (i10, i100) = (i % 10, i % 100);
        // A whole number of millions, such as 1 000 000 or 3 000 000.
        let millions = whole && n >= 1e6 && n.fract() == 0.0 && n % 1e6 == 0.0;
        match self {
            Rule::OneInteger | Rule::Italian if i == 1 && whole && n.trunc() == 1.0 => Plural::One,
            Rule::OneExact | Rule::Spanish if n == 1.0 => Plural::One,
            Rule::French if n < 2.0 => Plural::One,
            Rule::French | Rule::Spanish | Rule::Italian if millions => Plural::Many,
            Rule::Arabic if n.fract() != 0.0 => Plural::Other,
            Rule::Arabic => {
                let r = n % 100.0;
                if n == 0.0 {
                    Plural::Zero
                } else if n == 1.0 {
                    Plural::One
                } else if n == 2.0 {
                    Plural::Two
                } else if (3.0..=10.0).contains(&r) {
                    Plural::Few
                } else if (11.0..=99.0).contains(&r) {
                    Plural::Many
                } else {
                    Plural::Other
                }
            }
            Rule::Hindi if n <= 1.0 => Plural::One,
            Rule::EastSlavic if whole => {
                if i10 == 1 && i100 != 11 {
                    Plural::One
                } else if (2..=4).contains(&i10) && !(12..=14).contains(&i100) {
                    Plural::Few
                } else {
                    Plural::Many
                }
            }
            Rule::Polish if whole => {
                if n == 1.0 {
                    Plural::One
                } else if (2..=4).contains(&i10) && !(12..=14).contains(&i100) {
                    Plural::Few
                } else {
                    Plural::Many
                }
            }
            _ => Plural::Other,
        }
    }

    /// The form for `n` out of forms separated by `|`, given in the order of
    /// [`Rule::categories`]; the last stands in for one that is missing.
    pub(crate) fn pick(self, forms: &'static str, n: f64, v: usize) -> &'static str {
        let cat = self.of(n, v);
        let at = self
            .categories()
            .iter()
            .position(|c| *c == cat)
            .unwrap_or(0);
        let mut parts = forms.split('|');
        let last = forms.rsplit('|').next().unwrap_or(forms);
        parts.nth(at).unwrap_or(last)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rules_follow_the_last_digits() {
        let ru = |n: f64| Rule::EastSlavic.of(n, 0);
        assert_eq!(ru(1.0), Plural::One);
        assert_eq!(ru(21.0), Plural::One);
        assert_eq!(ru(11.0), Plural::Many);
        assert_eq!(ru(3.0), Plural::Few);
        assert_eq!(ru(13.0), Plural::Many);
        assert_eq!(ru(5.0), Plural::Many);
        assert_eq!(Rule::EastSlavic.of(1.5, 1), Plural::Other);
        let pl = |n: f64| Rule::Polish.of(n, 0);
        assert_eq!(pl(1.0), Plural::One);
        assert_eq!(pl(21.0), Plural::Many);
        assert_eq!(pl(22.0), Plural::Few);
        assert_eq!(Rule::OneInteger.of(1.0, 1), Plural::Other);
        assert_eq!(Rule::OneExact.of(1.0, 1), Plural::One);
        assert_eq!(Rule::French.of(0.0, 0), Plural::One);
        assert_eq!(Rule::French.of(1.5, 1), Plural::One);
        assert_eq!(Rule::French.of(1e6, 0), Plural::Many);
        assert_eq!(Rule::French.of(3e6, 0), Plural::Many);
        assert_eq!(Rule::French.of(1_500_000.0, 0), Plural::Other);
        assert_eq!(Rule::French.of(1e6, 1), Plural::Other);
        assert_eq!(Rule::Spanish.of(2e6, 0), Plural::Many);
        assert_eq!(Rule::Spanish.of(1.0, 1), Plural::One);
        assert_eq!(Rule::Italian.of(1.0, 1), Plural::Other);
        assert_eq!(Rule::Italian.of(5e6, 0), Plural::Many);
        let ar = |n: f64| Rule::Arabic.of(n, 0);
        assert_eq!(ar(0.0), Plural::Zero);
        assert_eq!(ar(1.0), Plural::One);
        assert_eq!(ar(2.0), Plural::Two);
        assert_eq!(ar(3.0), Plural::Few);
        assert_eq!(ar(110.0), Plural::Few);
        assert_eq!(ar(11.0), Plural::Many);
        assert_eq!(ar(199.0), Plural::Many);
        assert_eq!(ar(100.0), Plural::Other);
        assert_eq!(ar(102.0), Plural::Other);
        assert_eq!(Rule::Arabic.of(2.5, 1), Plural::Other);
        // Two forms stand for one and the rest, whatever else a rule names.
        assert_eq!(Rule::French.pick("a|b", 3e6, 0), "b");
        assert_eq!(Rule::None.of(1.0, 0), Plural::Other);
        assert_eq!(Rule::OneInteger.of(f64::NAN, 0), Plural::Other);
        assert_eq!(Rule::EastSlavic.pick("a|b|c|d", 2.0, 0), "b");
        assert_eq!(Rule::None.pick("x", 2.0, 0), "x");
        assert_eq!(Rule::OneInteger.pick("only", 2.0, 0), "only");
    }
}
