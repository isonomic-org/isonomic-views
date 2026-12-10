// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The utility-class subset: layout and spacing only, token values only.

use crate::components::RATIOS;
use crate::tokens::{BREAKPOINTS, SIZES, SPACING};

/// One utility class. More may be added, so a `match` needs a `_` arm.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Utility {
    Gap(u8),
    GapX(u8),
    GapY(u8),
    P(u8),
    Px(u8),
    Py(u8),
    Pt(u8),
    Pb(u8),
    /// `w-full`
    WFull,
    /// `w-<n>` in base units
    W(u16),
    /// `max-w-<n>` in base units
    MaxW(u16),
    HFull,
    H(u16),
    /// `min-h-<n>` in base units
    MinH(u16),
    /// `max-h-<n>` in base units: the box grows to this height, then scrolls.
    MaxH(u16),
    /// `aspect-<w>/<h>`, from the ratios `Image ratio` accepts.
    Aspect(&'static str),
    /// `place-<place>`: where a child of a `Stack` sits over the first child.
    Place(&'static str),
    /// `flex-1`
    Flex1,
    Grow,
    Shrink0,
    Wrap,
    ItemsStart,
    ItemsCenter,
    ItemsEnd,
    ItemsStretch,
    JustifyStart,
    JustifyCenter,
    JustifyEnd,
    JustifyBetween,
    GridCols(u8),
    ColSpan(u8),
    RowSpan(u8),
    /// `text-xs` .. `text-2xl`
    TextSize(&'static str),
    /// `font-medium`, `font-semibold`, `font-bold`
    Font(&'static str),
    TextLeft,
    TextCenter,
    TextRight,
    /// `text-muted`
    TextMuted,
    Truncate,
    /// `bg-muted`, `bg-surface`, `bg-accent`
    Bg(&'static str),
    Border,
    /// `rounded`, `rounded-sm|md|lg|xl|full|none`
    Rounded(&'static str),
    MinW0,
    /// `select-none`: text in this subtree cannot be selected.
    SelectNone,
    /// `select-text`: text in this subtree can be selected again.
    SelectText,
    /// `line-clamp-<n>`: text inside is cut after n lines, n from 1 to 6.
    LineClamp(u8),
}

const TEXT_SIZES: &[&str] = &["xs", "sm", "base", "lg", "xl", "2xl"];
const WEIGHTS: &[&str] = &["normal", "medium", "semibold", "bold"];
const BGS: &[&str] = &["muted", "surface", "accent"];
const RADII: &[&str] = &["none", "sm", "md", "lg", "xl", "full"];

/// Where a child of a `Stack` may sit: a vertical and a horizontal word.
pub const PLACES: &[&str] = &[
    "top-start",
    "top-center",
    "top-end",
    "center-start",
    "center",
    "center-end",
    "bottom-start",
    "bottom-center",
    "bottom-end",
];

/// Every utility pattern, for the authoring guide, as `(pattern, meaning)`. A pattern is one
/// or more class words separated by spaces. In a word, `N` stands for a number from the steps
/// the meaning gives, and `a|b|c` after a prefix stands for each word in turn
/// (`items-start|center` is `items-start` and `items-center`). `sm:… md:… lg:…` are the
/// breakpoint prefixes, which go before any other word.
pub const PATTERNS: &[(&str, &str)] = &[
    (
        "gap-N gap-x-N gap-y-N",
        "space between children; N in 0 1 2 3 4 5 6 8 10 12 (× 4 px)",
    ),
    ("p-N px-N py-N pt-N pb-N", "padding, same steps"),
    (
        "w-full w-N max-w-N h-full h-N",
        "size; N in 8 12 16 20 24 32 40 48 56 64 72 80 96 128 (× 4 px)",
    ),
    (
        "min-h-N max-h-N",
        "least and greatest height, same steps; a Row, Col, Card, ScrollArea or a Grid without `tracks` past its max-h scrolls",
    ),
    (
        "aspect-1/1|4/3|3/2|16/9|21/9|3/4|2/3|9/16",
        "keep width to height at this ratio",
    ),
    (
        "place-top-start|top-center|top-end|center-start|center|center-end|bottom-start|bottom-center|bottom-end",
        "where a child of a Stack sits over the first child (default top-start)",
    ),
    ("flex-1 grow shrink-0 min-w-0 wrap", "flex behaviour"),
    ("items-start|center|end|stretch", "cross-axis alignment"),
    ("justify-start|center|end|between", "main-axis alignment"),
    (
        "grid-cols-N col-span-N row-span-N",
        "grid columns, and the columns or rows a cell takes, N from 1 to 6",
    ),
    (
        "sm:… md:… lg:…",
        "any class above, applied only when the pane is at least 480, 720 or 1024 px wide",
    ),
    ("text-xs|sm|base|lg|xl|2xl", "text size"),
    ("font-normal|medium|semibold|bold", "text weight"),
    (
        "text-left|center|right text-muted truncate",
        "text alignment, muted color, one-line truncation",
    ),
    (
        "bg-muted|surface|accent border rounded rounded-sm|md|lg|xl|full|none",
        "surface, border and radius tokens",
    ),
    (
        "select-none select-text",
        "whether text inside can be selected and copied (it can by default)",
    ),
    (
        "line-clamp-N",
        "cut text inside after N lines with an ellipsis, N from 1 to 6",
    ),
];

/// Parse a class attribute. Returns the utilities and the words that are not utilities.
pub fn parse_class(s: &str) -> (Vec<Utility>, Vec<String>) {
    let mut ok = Vec::new();
    let mut bad = Vec::new();
    for w in s.split_whitespace() {
        let bare = match breakpoint(w) {
            Some((_, rest)) => rest,
            None => w,
        };
        match one(bare) {
            Some(u) => ok.push(u),
            None => bad.push(w.to_string()),
        }
    }
    (ok, bad)
}

/// A word's breakpoint prefix (`sm:`, `md:`, `lg:`) and the class after it.
fn breakpoint(w: &str) -> Option<(&str, &str)> {
    let (k, rest) = w.split_once(':')?;
    BREAKPOINTS
        .iter()
        .any(|(name, _)| *name == k)
        .then_some((k, rest))
}

/// The class words that hold in a pane `width` px wide, without their prefixes: the words
/// with no prefix first, then those of each breakpoint the width reaches, smallest first, so
/// a wider rule wins over a narrower one. Words with an unknown prefix are kept as they are.
pub fn resolve_class(s: &str, width: f32) -> String {
    let words: Vec<&str> = s.split_whitespace().collect();
    let mut out: Vec<&str> = words
        .iter()
        .copied()
        .filter(|w| breakpoint(w).is_none())
        .collect();
    for (name, at) in BREAKPOINTS {
        if width < *at {
            break;
        }
        out.extend(words.iter().filter_map(|w| match breakpoint(w) {
            Some((k, rest)) if k == *name => Some(rest),
            _ => None,
        }));
    }
    out.join(" ")
}

/// A prop value that may vary with the pane's width: a record such as
/// `{ base: 1, md: 2, lg: 4 }` gives the entry of the widest breakpoint the width reaches,
/// else `base`; any other value is itself.
pub fn at_width(v: &views_expr::Value, width: f32) -> views_expr::Value {
    let views_expr::Value::Map(m) = v else {
        return v.clone();
    };
    BREAKPOINTS
        .iter()
        .rev()
        .filter(|(_, at)| width >= *at)
        .find_map(|(name, _)| m.get(*name))
        .or_else(|| m.get("base"))
        .cloned()
        .unwrap_or_default()
}

fn pick(list: &'static [&'static str], v: &str) -> Option<&'static str> {
    list.iter().copied().find(|x| *x == v)
}

/// A number written as the guide lists it: digits only, no sign, no leading zero.
fn plain<T: std::str::FromStr>(v: &str) -> Option<T> {
    let digits = !v.is_empty() && v.bytes().all(|b| b.is_ascii_digit());
    (digits && (v == "0" || !v.starts_with('0')))
        .then(|| v.parse().ok())
        .flatten()
}

fn step(v: &str) -> Option<u8> {
    plain::<u8>(v).filter(|n| SPACING.contains(n))
}

fn size(v: &str) -> Option<u16> {
    plain::<u16>(v).filter(|n| SIZES.contains(n))
}

fn cols(v: &str) -> Option<u8> {
    plain::<u8>(v).filter(|n| (1..=6).contains(n))
}

fn one(w: &str) -> Option<Utility> {
    use Utility::*;
    Some(match w {
        "w-full" => WFull,
        "h-full" => HFull,
        "flex-1" => Flex1,
        "grow" => Grow,
        "shrink-0" => Shrink0,
        "wrap" | "flex-wrap" => Wrap,
        "items-start" => ItemsStart,
        "items-center" => ItemsCenter,
        "items-end" => ItemsEnd,
        "items-stretch" => ItemsStretch,
        "justify-start" => JustifyStart,
        "justify-center" => JustifyCenter,
        "justify-end" => JustifyEnd,
        "justify-between" => JustifyBetween,
        "text-left" => TextLeft,
        "text-center" => TextCenter,
        "text-right" => TextRight,
        "text-muted" => TextMuted,
        "truncate" => Truncate,
        "border" => Border,
        "rounded" => Rounded("md"),
        "min-w-0" => MinW0,
        "select-none" => SelectNone,
        "select-text" => SelectText,
        _ if w.starts_with("place-") => Place(pick(PLACES, &w["place-".len()..])?),
        _ => {
            let (k, v) = w.rsplit_once('-')?;
            match k {
                "line-clamp" => LineClamp(cols(v)?),
                "gap" => Gap(step(v)?),
                "gap-x" => GapX(step(v)?),
                "gap-y" => GapY(step(v)?),
                "p" => P(step(v)?),
                "px" => Px(step(v)?),
                "py" => Py(step(v)?),
                "pt" => Pt(step(v)?),
                "pb" => Pb(step(v)?),
                "w" => W(size(v)?),
                "max-w" => MaxW(size(v)?),
                "h" => H(size(v)?),
                "min-h" => MinH(size(v)?),
                "max-h" => MaxH(size(v)?),
                "aspect" => Aspect(pick(RATIOS, v)?),
                "row-span" => RowSpan(cols(v)?),
                "grid-cols" => GridCols(cols(v)?),
                "col-span" => ColSpan(cols(v)?),
                "text" => TextSize(pick(TEXT_SIZES, v)?),
                "font" => Font(pick(WEIGHTS, v)?),
                "bg" => Bg(pick(BGS, v)?),
                "rounded" => Rounded(pick(RADII, v)?),
                _ => return None,
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokens_only() {
        let (ok, bad) = parse_class(
            "gap-3 p-4 w-full grid-cols-3 text-lg font-bold bg-muted rounded-lg p-[13px] bg-red-500 w-17 gap-7",
        );
        assert_eq!(ok.len(), 8);
        assert_eq!(bad, ["p-[13px]", "bg-red-500", "w-17", "gap-7"]);
    }

    #[test]
    fn layout_words() {
        let (ok, bad) = parse_class("min-h-24 max-h-12 aspect-16/9 place-center row-span-2");
        assert!(bad.is_empty(), "{bad:?}");
        assert_eq!(
            ok,
            [
                Utility::MinH(24),
                Utility::MaxH(12),
                Utility::Aspect("16/9"),
                Utility::Place("center"),
                Utility::RowSpan(2),
            ]
        );
        let (_, bad) = parse_class("aspect-5/7 place-middle row-span-7 min-h-17");
        assert_eq!(bad.len(), 4);
    }

    #[test]
    fn a_record_picks_by_width() {
        use views_expr::Value;
        let rec = |pairs: &[(&str, f64)]| {
            Value::Map(std::sync::Arc::new(
                pairs
                    .iter()
                    .map(|(k, v)| (k.to_string(), Value::Num(*v)))
                    .collect(),
            ))
        };
        let v = rec(&[("base", 1.), ("md", 2.), ("lg", 4.)]);
        let at = |w| at_width(&v, w).as_num();
        assert_eq!(
            [at(0.), at(719.), at(720.), at(1023.), at(1024.)],
            [Some(1.), Some(1.), Some(2.), Some(2.), Some(4.)]
        );
        let sparse = rec(&[("sm", 3.)]);
        assert_eq!(at_width(&sparse, 400.), Value::Null);
        assert_eq!(at_width(&sparse, 2000.).as_num(), Some(3.));
        assert_eq!(at_width(&Value::Num(5.), 0.).as_num(), Some(5.));
    }

    #[test]
    fn breakpoints_resolve_by_width() {
        let c = "lg:gap-8 gap-2 md:gap-6 sm:p-2 xl:gap-1";
        assert_eq!(resolve_class(c, 400.0), "gap-2 xl:gap-1");
        assert_eq!(resolve_class(c, 480.0), "gap-2 xl:gap-1 p-2");
        assert_eq!(resolve_class(c, 719.0), "gap-2 xl:gap-1 p-2");
        assert_eq!(resolve_class(c, 720.0), "gap-2 xl:gap-1 p-2 gap-6");
        assert_eq!(resolve_class(c, 2000.0), "gap-2 xl:gap-1 p-2 gap-6 gap-8");
        let (_, bad) = parse_class(c);
        assert_eq!(bad, ["xl:gap-1"]);
        let (_, bad) = parse_class("md:hover:gap-2 md:p-[3px] md:");
        assert_eq!(bad.len(), 3);
    }
}
