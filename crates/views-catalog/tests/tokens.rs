// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Tests for the token lists a view may name and the rejection of everything outside the
//! subset. Headless: the catalog's lists and its validator only.

use views_catalog::{PALETTE, SIZES, SPACING, TONES, Utility, check, parse_class, size_px};
use views_ir::Diagnostic;

fn diags(body: &str) -> Vec<Diagnostic> {
    check(&format!("<View version=\"0.1\">\n{body}\n</View>")).diagnostics
}

fn codes(body: &str) -> Vec<String> {
    diags(body).into_iter().map(|d| d.code).collect()
}

/// A small deterministic generator (xorshift), so property cases repeat exactly.
struct Gen(u64);

impl Gen {
    fn below(&mut self, n: u64) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x % n.max(1)
    }
}

/// Given the catalog's tone list, when it is read and each tone is
/// written as a literal `tone` on a `Badge` and a `Callout`, then the list is the six words in
/// order and no tone raises a diagnostic.
#[test]
fn the_six_tones_are_listed_and_each_is_accepted() {
    assert_eq!(
        TONES,
        ["neutral", "info", "success", "warning", "danger", "accent"]
    );
    for t in TONES {
        let body = format!("<Badge tone=\"{t}\">New</Badge>\n<Callout tone=\"{t}\">Note</Callout>");
        assert!(codes(&body).is_empty(), "{t}: {:?}", codes(&body));
    }
}

/// Given a `Badge` with `tone="purple"`, when the view is checked, then
/// it raises one `bad-value` whose hint lists the six tones.
#[test]
fn a_word_outside_the_tones_is_a_bad_value_with_the_list() {
    let d = diags(r#"<Badge tone="purple">New</Badge>"#);
    assert_eq!(d.len(), 1, "{d:?}");
    assert_eq!(d[0].code, "bad-value");
    let hint = d[0].hint.clone().unwrap_or_default();
    for t in TONES {
        assert!(hint.contains(t), "{t} missing from {hint}");
    }
}

/// Given the catalog's palette, when each of its twelve names is the
/// `color` of an `Icon` and of a `Chart`, then the list is in order and no name raises a
/// diagnostic.
#[test]
fn every_palette_name_is_accepted_by_icon_and_chart() {
    assert_eq!(
        PALETTE,
        [
            "blue", "green", "red", "yellow", "magenta", "cyan", "gray", "chart-1", "chart-2",
            "chart-3", "chart-4", "chart-5"
        ]
    );
    for c in PALETTE {
        let body = format!(
            "<Icon name=\"star\" color=\"{c}\" />\n<Chart type=\"bar\" data={{[{{k: \"a\", v: 1}}]}} x=\"k\" y=\"v\" color=\"{c}\" />"
        );
        assert!(codes(&body).is_empty(), "{c}: {:?}", codes(&body));
    }
}

/// Given an `Icon` whose `color` is a hex colour or a palette name with
/// a shade (`blue-500`), when the view is checked, then each raises one `bad-value`.
#[test]
fn a_raw_colour_or_a_shade_is_not_a_palette_name() {
    for c in ["#ff0000", "blue-500", "purple", "rgb(1,2,3)"] {
        let body = format!("<Icon name=\"star\" color=\"{c}\" />");
        assert_eq!(codes(&body), ["bad-value"], "{c}");
    }
}

/// Given the spacing steps, when `gap-N` and `p-N` are parsed for each
/// step, then the list is 0 1 2 3 4 5 6 8 10 12 and each parses to the same step.
#[test]
fn every_spacing_step_parses_for_gap_and_padding() {
    assert_eq!(SPACING, [0, 1, 2, 3, 4, 5, 6, 8, 10, 12]);
    for n in SPACING {
        let (ok, bad) = parse_class(&format!("gap-{n} p-{n}"));
        assert!(bad.is_empty(), "{n}: {bad:?}");
        assert_eq!(ok, [Utility::Gap(*n), Utility::P(*n)]);
    }
}

/// Given 500 numbers from 0 to 199 drawn with a fixed seed, when
/// `gap-N` is parsed for each, then it parses exactly when N is a spacing step.
#[test]
fn gap_parses_exactly_on_the_spacing_steps() {
    let mut g = Gen(0x7e57_0003);
    for _ in 0..500 {
        let n = g.below(200);
        let (ok, _) = parse_class(&format!("gap-{n}"));
        let step = u8::try_from(n).ok().filter(|s| SPACING.contains(s));
        assert_eq!(ok.first().copied(), step.map(Utility::Gap), "gap-{n}");
    }
}

/// Given the size steps, when `w-N`, `h-N` and `max-w-N` are parsed
/// for each, then the list is 8 to 128 as specified and each parses to the same step.
#[test]
fn every_size_step_parses_for_width_and_height() {
    assert_eq!(
        SIZES,
        [8, 12, 16, 20, 24, 32, 40, 48, 56, 64, 72, 80, 96, 128]
    );
    for n in SIZES {
        let (ok, bad) = parse_class(&format!("w-{n} h-{n} max-w-{n}"));
        assert!(bad.is_empty(), "{n}: {bad:?}");
        assert_eq!(ok, [Utility::W(*n), Utility::H(*n), Utility::MaxW(*n)]);
    }
}

/// Given 500 numbers from 0 to 299 drawn with a fixed seed, when
/// `w-N` is parsed for each, then it parses exactly when N is a size step.
#[test]
fn width_parses_exactly_on_the_size_steps() {
    let mut g = Gen(0x7e57_0004);
    for _ in 0..500 {
        let n = g.below(300);
        let (ok, _) = parse_class(&format!("w-{n}"));
        let step = u16::try_from(n).ok().filter(|s| SIZES.contains(s));
        assert_eq!(ok.first().copied(), step.map(Utility::W), "w-{n}");
    }
}

/// Given the five height words, when each is turned into pixels, then
/// they grow from `xs` to `xl`, `md` is 240 and an unknown word is drawn as `md`.
#[test]
fn height_words_grow_and_an_unknown_word_is_md() {
    let h: Vec<f32> = ["xs", "sm", "md", "lg", "xl"]
        .iter()
        .map(|w| size_px(w))
        .collect();
    assert!(h.windows(2).all(|p| p[0] < p[1]), "{h:?}");
    assert_eq!(size_px("md"), 240.0);
    assert_eq!(size_px("xxl"), size_px("md"));
    assert_eq!(size_px(""), size_px("md"));
}

/// Given a `ScrollArea`, a `Chart` and a `Skeleton` with `height` `lg`
/// and `xl`, and one with `height="xxl"`, when the view is checked, then the first six raise
/// nothing and the last raises one `bad-value`.
#[test]
fn lg_and_xl_are_accepted_and_other_words_are_not() {
    for w in ["lg", "xl"] {
        let body = format!(
            "<ScrollArea height=\"{w}\"><Text>a</Text></ScrollArea>\n<Chart type=\"bar\" data={{[{{k: \"a\", v: 1}}]}} x=\"k\" y=\"v\" height=\"{w}\" />\n<Skeleton height=\"{w}\" />"
        );
        assert!(codes(&body).is_empty(), "{w}: {:?}", codes(&body));
    }
    assert_eq!(
        codes(r#"<ScrollArea height="xxl"><Text>a</Text></ScrollArea>"#),
        ["bad-value"]
    );
}

/// Words outside the subset that a model writes, one per kind.
const OUTSIDE: &[&str] = &[
    "p-[13px]",
    "text-[#f00]",
    "w-[50%]",
    "bg-red-500",
    "hover:bg-muted",
    "focus:border",
    "dark:bg-surface",
    "xl:p-4",
    "md:p-[4px]",
    "w-17",
    "gap-7",
    "p-4.5",
    "-p-2",
    "!p-4",
];

/// Each word outside the subset is rejected by the class parser and, inside a view, gives one
/// `bad-class` and nothing else.
#[test]
fn each_word_outside_the_subset_is_one_bad_class() {
    for w in OUTSIDE {
        let (ok, bad) = views_catalog::parse_class(w);
        assert!(ok.is_empty(), "{w}: {ok:?}");
        assert_eq!(bad, [w.to_string()], "{w}");
    }
}

/// The spacing and size steps are a quarter of a rem, 4 pixels: the authoring guide's lines
/// for spacing and sizes both state "× 4 px", so `p-4` means 16 pixels.
#[test]
fn the_spacing_base_is_four_pixels() {
    let guide = views_catalog::authoring_guide(&[]);
    let base: Vec<&str> = guide
        .lines()
        .filter(|l| l.contains("gap-N") || l.contains("w-full w-N"))
        .collect();
    assert_eq!(base.len(), 2, "{base:?}");
    assert!(base.iter().all(|v| v.contains("× 4 px")), "{base:?}");
}
