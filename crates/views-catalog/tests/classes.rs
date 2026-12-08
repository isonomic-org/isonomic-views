// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Tests for the utility-class subset: every word of each family
//! parses to its utility and passes the validator inside a view, and the words next to the
//! family that are not in it are rejected. Headless: the catalog only.

use views_catalog::{Utility, check, parse_class};

/// The diagnostic codes for one `Row` with this class around one `Text`.
fn codes(class: &str) -> Vec<String> {
    let src = format!(
        "<View version=\"0.1\">\n<Row class=\"{class}\"><Text class=\"{class}\">a</Text></Row>\n</View>"
    );
    check(&src)
        .diagnostics
        .into_iter()
        .map(|d| d.code)
        .collect()
}

/// Each word parses to its utility alone, and the whole list passes the validator.
fn family(words: &[(&str, Utility)]) {
    for (w, u) in words {
        let (ok, bad) = parse_class(w);
        assert!(bad.is_empty(), "{w} rejected");
        assert_eq!(ok, [*u], "{w}");
    }
    let all: Vec<&str> = words.iter().map(|(w, _)| *w).collect();
    let all = all.join(" ");
    assert!(codes(&all).is_empty(), "{all}: {:?}", codes(&all));
}

/// Each word is rejected with one `bad-class` per place it is used.
fn outside(words: &[&str]) {
    for w in words {
        assert!(parse_class(w).0.is_empty(), "{w} parsed");
        assert_eq!(codes(w), ["bad-class", "bad-class"], "{w}");
    }
}

/// Given `gap-3`, `gap-x-2` and `gap-y-5`, when each is parsed and all
/// are checked on a `Row`, then each parses to its own utility and the view is clean, while
/// `gap-x-7` and `gap-z-2` are each a `bad-class`.
#[test]
fn gap_on_both_axes_and_on_one() {
    use Utility::*;
    family(&[
        ("gap-3", Gap(3)),
        ("gap-x-2", GapX(2)),
        ("gap-y-5", GapY(5)),
    ]);
    outside(&["gap-x-7", "gap-z-2", "gap-x"]);
}

/// Given `p-1`, `px-2`, `py-3`, `pt-4` and `pb-5`, when each is parsed
/// and checked, then each parses to its own padding, while `pl-4`, `pr-4` and every margin
/// (`m-2`, `mx-2`, `mt-1`) are a `bad-class` because gap replaces margin by design.
#[test]
fn padding_on_every_supported_side_and_no_margin() {
    use Utility::*;
    family(&[
        ("p-1", P(1)),
        ("px-2", Px(2)),
        ("py-3", Py(3)),
        ("pt-4", Pt(4)),
        ("pb-5", Pb(5)),
    ]);
    outside(&["pl-4", "pr-4", "m-2", "mx-2", "mt-1", "px-7"]);
}

/// Given `w-full`, `w-16`, `max-w-32`, `h-full` and `h-8`, when each is
/// parsed and checked, then each parses to its own size, while `h-17`, `min-h-17` and
/// `w-screen` are each a `bad-class`.
#[test]
fn width_and_height_words() {
    use Utility::*;
    family(&[
        ("w-full", WFull),
        ("w-16", W(16)),
        ("max-w-32", MaxW(32)),
        ("h-full", HFull),
        ("h-8", H(8)),
        ("min-h-8", MinH(8)),
        ("max-h-32", MaxH(32)),
    ]);
    outside(&["h-17", "min-h-17", "w-screen", "max-h-7"]);
}

/// Given `flex-1`, `grow`, `shrink-0`, `min-w-0`, `wrap` and its
/// alias `flex-wrap`, when each is parsed and checked, then each parses to its flex utility,
/// while `shrink`, `grow-0` and `flex-2` are each a `bad-class`.
#[test]
fn flex_behaviour_words() {
    use Utility::*;
    family(&[
        ("flex-1", Flex1),
        ("grow", Grow),
        ("shrink-0", Shrink0),
        ("min-w-0", MinW0),
        ("wrap", Wrap),
        ("flex-wrap", Wrap),
    ]);
    outside(&["shrink", "grow-0", "flex-2", "nowrap"]);
}

/// Given the four `items-*` words, when each is parsed and checked,
/// then each parses to its cross-axis alignment, while `items-baseline` is a `bad-class`.
#[test]
fn cross_axis_alignment_words() {
    use Utility::*;
    family(&[
        ("items-start", ItemsStart),
        ("items-center", ItemsCenter),
        ("items-end", ItemsEnd),
        ("items-stretch", ItemsStretch),
    ]);
    outside(&["items-baseline", "items-middle"]);
}

/// Given the four `justify-*` words, when each is parsed and checked,
/// then each parses to its main-axis alignment, while `justify-around` and `justify-evenly`
/// are each a `bad-class`.
#[test]
fn main_axis_alignment_words() {
    use Utility::*;
    family(&[
        ("justify-start", JustifyStart),
        ("justify-center", JustifyCenter),
        ("justify-end", JustifyEnd),
        ("justify-between", JustifyBetween),
    ]);
    outside(&["justify-around", "justify-evenly"]);
}

/// Given `grid-cols-N` and `col-span-N` for N from 1 to 6, when each is
/// parsed and checked, then each parses with its N, while N of 0 or 7 is a `bad-class`.
#[test]
fn grid_columns_and_spans_from_one_to_six() {
    use Utility::*;
    let mut words = Vec::new();
    let names: Vec<(String, String)> = (1..=6u8)
        .map(|n| (format!("grid-cols-{n}"), format!("col-span-{n}")))
        .collect();
    for (n, (g, c)) in (1..=6u8).zip(&names) {
        words.push((g.as_str(), GridCols(n)));
        words.push((c.as_str(), ColSpan(n)));
    }
    family(&words);
    outside(&[
        "grid-cols-0",
        "grid-cols-7",
        "col-span-0",
        "col-span-7",
        "col-span-full",
    ]);
}

/// Given the six text size words, when each is parsed and checked, then
/// each parses to its size, while `text-3xl` and `text-md` are each a `bad-class`.
#[test]
fn text_size_words() {
    use Utility::*;
    family(&[
        ("text-xs", TextSize("xs")),
        ("text-sm", TextSize("sm")),
        ("text-base", TextSize("base")),
        ("text-lg", TextSize("lg")),
        ("text-xl", TextSize("xl")),
        ("text-2xl", TextSize("2xl")),
    ]);
    outside(&["text-3xl", "text-md"]);
}

/// Given the four weight words, when each is parsed and checked, then
/// each parses to its weight, while `font-light` and `font-black` are each a `bad-class`.
#[test]
fn text_weight_words() {
    use Utility::*;
    family(&[
        ("font-normal", Font("normal")),
        ("font-medium", Font("medium")),
        ("font-semibold", Font("semibold")),
        ("font-bold", Font("bold")),
    ]);
    outside(&["font-light", "font-black", "font-mono"]);
}

/// Given `text-left`, `text-center`, `text-right`, `text-muted` and
/// `truncate`, when each is parsed and checked, then each parses to its utility, while
/// `text-justify` and `text-red` are each a `bad-class`.
#[test]
fn text_alignment_muted_and_truncate() {
    use Utility::*;
    family(&[
        ("text-left", TextLeft),
        ("text-center", TextCenter),
        ("text-right", TextRight),
        ("text-muted", TextMuted),
        ("truncate", Truncate),
    ]);
    outside(&["text-justify", "text-red", "text-ellipsis"]);
}

/// Given `bg-muted`, `bg-surface`, `bg-accent` and `border`, when each
/// is parsed and checked, then each parses to its surface or border token, while `bg-red`,
/// `bg-white` and `border-2` are each a `bad-class`.
#[test]
fn surface_and_border_words() {
    use Utility::*;
    family(&[
        ("bg-muted", Bg("muted")),
        ("bg-surface", Bg("surface")),
        ("bg-accent", Bg("accent")),
        ("border", Border),
    ]);
    outside(&["bg-red", "bg-white", "border-2", "border-red"]);
}

/// Given the seven radius words, when each is parsed and checked, then
/// `rounded` is the `md` radius and the others parse to their own, while `rounded-2xl` and
/// `rounded-t-md` are each a `bad-class`.
#[test]
fn radius_words() {
    use Utility::*;
    family(&[
        ("rounded", Rounded("md")),
        ("rounded-sm", Rounded("sm")),
        ("rounded-md", Rounded("md")),
        ("rounded-lg", Rounded("lg")),
        ("rounded-xl", Rounded("xl")),
        ("rounded-full", Rounded("full")),
        ("rounded-none", Rounded("none")),
    ]);
    outside(&["rounded-2xl", "rounded-t-md"]);
}

/// Given every word of the subset in one class
/// string, when it is parsed, then every word parses, in the order written, and parsing the
/// words one by one gives the same utilities.
#[test]
fn the_whole_subset_parses_in_order() {
    let all = "gap-1 gap-x-2 gap-y-3 p-1 px-2 py-3 pt-4 pb-5 w-full w-8 max-w-128 h-full h-12 \
        flex-1 grow shrink-0 min-w-0 wrap items-start items-center items-end items-stretch \
        justify-start justify-center justify-end justify-between grid-cols-6 col-span-1 \
        text-xs text-sm text-base text-lg text-xl text-2xl font-normal font-medium \
        font-semibold font-bold text-left text-center text-right text-muted truncate bg-muted \
        bg-surface bg-accent border rounded rounded-sm rounded-md rounded-lg rounded-xl \
        rounded-full rounded-none";
    let (ok, bad) = parse_class(all);
    assert!(bad.is_empty(), "{bad:?}");
    let one_by_one: Vec<Utility> = all
        .split_whitespace()
        .flat_map(|w| parse_class(w).0)
        .collect();
    assert_eq!(ok, one_by_one);
    assert_eq!(ok.len(), all.split_whitespace().count());
}
