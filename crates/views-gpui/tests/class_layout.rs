// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Headless window tests that measure, in pixels, what these classes draw: `gap-x-N` and
//! `gap-y-N`; `px-N`, `py-N`, `pt-N` and `pb-N`; `w-N`, `max-w-N`, `w-full`, `h-N` and
//! `h-full`; `grow`, `shrink-0`, and `flex-1` with `min-w-0`; the four `items-*` and four
//! `justify-*` words; `grid-cols-N` with `col-span-N`; that each text size is taller than the
//! one before and bold wider than normal; `truncate`; and the inset of `border`. They also
//! measure the height of a `ScrollArea` and a `Chart` for each height word. Text alignment,
//! `text-muted`, the background and radius classes change nothing measurable here; their
//! mapping onto the tokens is tested in `tokens.rs`. The two corpus views that use every
//! palette name and class kind draw with no diagnostic in light and dark.
//!
//! Like `live.rs`, this file has its own `main`: the UI platform must be created on the main
//! thread.

#[path = "grid_support/mod.rs"]
mod grid_support;

mod theme_support;

use grid_support::{Shown, f, probe, run};
use ui::{Bounds, Pixels};
use views_catalog::size_px;
use views_gpui::style::UNIT;

/// The window's width.
const W: f32 = 480.;
/// Where the view's content starts: inside the `View`'s padding of four spacing steps.
const PAD: f32 = 4. * UNIT;
const INNER: f32 = W - 2. * PAD;

/// `n` spacing or size steps in pixels, as the class `gap-n`, `p-n`, `w-n` or `h-n` gives.
fn st(n: u16) -> f32 {
    f32::from(n) * UNIT
}

fn near(a: f32, b: f32, what: &str) {
    assert!((a - b).abs() <= 1.0, "{what}: {a} is not {b}");
}

/// The boxes of the measurable texts of a view with this body, in order.
fn boxes(body: &str, n: usize) -> Vec<Bounds<Pixels>> {
    let mut s = Shown::new(&format!(r#"<View version="0.1">{body}</View>"#), W, 900.);
    assert!(s.codes().is_empty(), "{body}: {:?}", s.codes());
    (0..n).map(|i| s.text_bounds("Text", i)).collect()
}

fn a() -> String {
    probe("A", "")
}

fn b() -> String {
    probe("B", "")
}

/// Given a `Row` with `gap-x-5` and a `Col` with `gap-y-5`, when drawn, then two children
/// are 20 px apart across the row and down the column.
fn gap_on_one_axis_spaces_one_axis() {
    let r = boxes(&format!(r#"<Row class="gap-x-5">{}{}</Row>"#, a(), b()), 2);
    near(f(r[1].left()) - f(r[0].right()), st(5), "across");
    let c = boxes(&format!(r#"<Col class="gap-y-5">{}{}</Col>"#, a(), b()), 2);
    near(f(c[1].top()) - f(c[0].bottom()), st(5), "down");
}

/// Given a `Col` with `px-3 pt-4 pb-5` and one with `py-2`, when drawn, then the child sits
/// 12 px in from each side and 16 px down, the next box starts 20 px below it, and `py-2`
/// puts 8 px above the child.
fn padding_on_each_side_moves_the_child() {
    let p = boxes(
        &format!(
            r#"<Col class="gap-0"><Col class="px-3 pt-4 pb-5">{}</Col>{}</Col>"#,
            a(),
            b()
        ),
        2,
    );
    near(f(p[0].left()), PAD + st(3), "left");
    near(f(p[0].right()), W - PAD - st(3), "right");
    near(f(p[0].top()), PAD + st(4), "top");
    near(f(p[1].top()) - f(p[0].bottom()), st(5), "bottom");
    let y = boxes(&format!(r#"<Col class="py-2">{}</Col>"#, a()), 1);
    near(f(y[0].top()), PAD + st(2), "py");
}

/// Given boxes with `w-24`, `max-w-24`, `w-full`, `h-16` and `h-full`, when drawn, then they
/// are 96 px wide, at most 96 px wide, the full width, 64 px tall, and as tall as a 64 px row.
fn width_and_height_size_the_box() {
    let w = boxes(
        &format!(
            r#"<Row class="gap-0"><Col class="w-24 shrink-0">{}</Col>{}</Row>"#,
            a(),
            b()
        ),
        2,
    );
    near(f(w[0].size.width), st(24), "w-24");
    near(f(w[1].left()), PAD + st(24), "after w-24");
    let m = boxes(&format!(r#"<Col class="max-w-24">{}</Col>"#, a()), 1);
    near(f(m[0].size.width), st(24), "max-w-24");
    let full = boxes(
        &format!(
            r#"<Row class="gap-0"><Col class="w-full">{}</Col></Row>"#,
            a()
        ),
        1,
    );
    near(f(full[0].size.width), INNER, "w-full");
    let h = boxes(
        &format!(
            r#"<Col class="gap-0"><Col class="h-16">{}</Col>{}</Col>"#,
            a(),
            b()
        ),
        2,
    );
    near(f(h[1].top()), PAD + st(16), "after h-16");
    let hf = boxes(
        &format!(
            r#"<Row class="h-16 items-start"><Col class="h-full justify-end">{}</Col></Row>"#,
            a()
        ),
        1,
    );
    near(f(hf[0].bottom()), PAD + st(16), "h-full");
}

/// Given a `Row` holding a `grow` box and a `shrink-0 w-24` box, and one holding a long
/// `flex-1 min-w-0` box beside it, when drawn, then the first box takes the rest of the row,
/// and the long box does not push the fixed one out of the row.
fn flex_behaviour_shares_the_row() {
    let g = boxes(
        &format!(
            r#"<Row class="gap-0"><Col class="grow">{}</Col><Col class="shrink-0 w-24">{}</Col></Row>"#,
            a(),
            b()
        ),
        2,
    );
    near(f(g[0].size.width), INNER - st(24), "grow");
    near(f(g[1].size.width), st(24), "shrink-0");
    let long = probe(&"word ".repeat(60), "truncate");
    let m = boxes(
        &format!(
            r#"<Row class="gap-0"><Col class="flex-1 min-w-0">{long}</Col><Col class="shrink-0 w-24">{}</Col></Row>"#,
            b()
        ),
        2,
    );
    near(f(m[1].right()), W - PAD, "the fixed box stays in the row");
    near(f(m[0].right()), W - PAD - st(24), "the long box shrinks");
}

/// Given a 64 px `Row` with each `items-*` word, when drawn, then its child sits at the top,
/// the middle or the bottom, or fills the row's height.
fn cross_axis_alignment_places_the_child() {
    let at = |word: &str| boxes(&format!(r#"<Row class="h-16 {word}">{}</Row>"#, a()), 1)[0];
    near(f(at("items-start").top()), PAD, "start");
    near(f(at("items-end").bottom()), PAD + st(16), "end");
    let c = at("items-center");
    near(
        (f(c.top()) + f(c.bottom())) / 2.,
        PAD + st(16) / 2.,
        "center",
    );
    // A stretched column is as tall as the row, so its last child can sit at the bottom.
    let tall = |word: &str| {
        boxes(
            &format!(
                r#"<Row class="{word}"><Col class="h-16">{}</Col><Col class="justify-end">{}</Col></Row>"#,
                a(),
                b()
            ),
            2,
        )[1]
    };
    near(f(tall("items-stretch").bottom()), PAD + st(16), "stretch");
    assert!(
        f(tall("items-start").bottom()) < PAD + st(16) / 2.,
        "start does not stretch"
    );
}

/// Given a `Row` with each `justify-*` word, when drawn, then its child sits at the start,
/// the middle or the end, `justify-between` puts two children at the two ends, and the class
/// wins over the `justify` prop.
fn main_axis_alignment_places_the_child() {
    let at = |word: &str| boxes(&format!(r#"<Row class="{word}">{}</Row>"#, a()), 1)[0];
    near(f(at("justify-start").left()), PAD, "start");
    near(f(at("justify-end").right()), W - PAD, "end");
    let c = at("justify-center");
    near((f(c.left()) + f(c.right())) / 2., W / 2., "center");
    let both = boxes(
        &format!(r#"<Row class="justify-between">{}{}</Row>"#, a(), b()),
        2,
    );
    near(f(both[0].left()), PAD, "between, first");
    near(f(both[1].right()), W - PAD, "between, last");
    let over = boxes(
        &format!(r#"<Row justify="end" class="justify-start">{}</Row>"#, a()),
        1,
    );
    near(f(over[0].left()), PAD, "the class wins");
}

/// Given a `Col` with `grid-cols-3 gap-3` holding four texts, the first with `col-span-2`,
/// when drawn, then the first is two columns and a gap wide, the second shares its row, and
/// the third starts the next row at the left.
fn grid_columns_and_span_lay_out_cells() {
    let col = (INNER - 2. * st(3)) / 3.;
    let g = boxes(
        &format!(
            r#"<Col class="grid-cols-3 gap-3">{}{}{}{}</Col>"#,
            probe("A", "col-span-2"),
            b(),
            probe("C", ""),
            probe("D", "")
        ),
        4,
    );
    near(f(g[0].size.width), 2. * col + st(3), "spans two");
    near(f(g[1].size.width), col, "one column");
    near(f(g[1].top()), f(g[0].top()), "same row");
    near(f(g[2].left()), PAD, "next row");
    near(f(g[3].left()) - f(g[2].right()), st(3), "column gap");
}

/// Given a text in each size and a short text in each weight, when drawn, then each size is
/// taller than the one before, and bold is wider than normal.
fn text_size_and_weight_change_the_text() {
    let sizes = ["xs", "sm", "base", "lg", "xl", "2xl"];
    let body: String = sizes
        .iter()
        .map(|s| probe("Size", &format!("text-{s}")))
        .collect();
    let t = boxes(&body, sizes.len());
    for i in 1..t.len() {
        assert!(
            f(t[i].size.height) > f(t[i - 1].size.height),
            "text-{} is taller than text-{}",
            sizes[i],
            sizes[i - 1]
        );
    }
    let weights = ["normal", "medium", "semibold", "bold"];
    let body: String = weights
        .iter()
        .map(|w| {
            format!(
                r#"<Row>{}</Row>"#,
                probe("Weight words", &format!("font-{w}"))
            )
        })
        .collect();
    let w = boxes(&body, weights.len());
    for i in 1..w.len() {
        assert!(
            f(w[i].size.width) >= f(w[i - 1].size.width),
            "font-{} is not narrower than font-{}",
            weights[i],
            weights[i - 1]
        );
    }
    assert!(f(w[3].size.width) > f(w[0].size.width), "bold is wider");
}

/// Given a long text in a 96 px box, with and without `truncate`, when drawn, then with it
/// the text is one line tall, and without it the text wraps onto more lines.
fn truncate_keeps_one_line() {
    let long = "word ".repeat(40);
    let t = boxes(
        &format!(
            r#"<Col class="w-24">{}{}{}</Col>"#,
            probe("A", ""),
            probe(&long, "truncate"),
            probe(&long, "")
        ),
        3,
    );
    near(f(t[1].size.height), f(t[0].size.height), "one line");
    assert!(f(t[2].size.height) > 2. * f(t[0].size.height), "wraps");
}

/// The width of the line `border` draws.
const BORDER: f32 = 1.;

/// Given a `Col` with `border`, when drawn, then its child sits one pixel in from each side.
fn border_is_one_pixel() {
    let t = boxes(&format!(r#"<Col class="border gap-0">{}</Col>"#, a()), 1);
    near(f(t[0].left()), PAD + BORDER, "left");
    near(f(t[0].top()), PAD + BORDER, "top");
}

/// Given a `ScrollArea` and a `Chart` with each height word followed by a text, when drawn,
/// then the text moves down by the height the catalog gives the word (`size_px`), and each
/// word is taller than the one before.
fn height_words_set_the_height() {
    let words = ["xs", "sm", "md", "lg", "xl"];
    // The measured text after `el`, which holds `inner` measured texts of its own.
    let after = |el: &str, inner: usize| {
        boxes(
            &format!(r#"<Col class="gap-0">{el}{}</Col>"#, probe("After", "")),
            inner + 1,
        )[inner]
    };
    let mut last = 0.;
    for word in words {
        let s = after(
            &format!(r#"<ScrollArea height="{word}">{}</ScrollArea>"#, a()),
            1,
        );
        near(
            f(s.top()),
            PAD + size_px(word),
            &format!("ScrollArea {word}"),
        );
        assert!(f(s.top()) > last, "{word} is taller than the word before");
        last = f(s.top());
    }
    let chart = |word: &str| {
        let el = format!(
            r#"<Chart type="bar" data={{[{{k: "a", v: 1}}]}} x="k" y="v" height="{word}" />"#
        );
        f(after(&el, 0).top())
    };
    let md = chart("md");
    for word in words {
        near(
            chart(word) - md,
            size_px(word) - size_px("md"),
            &format!("Chart {word}"),
        );
    }
}

/// Given the corpus views that use every palette name, the large height words and every
/// class, when each is drawn in light and in dark, then it raises no diagnostic and the
/// frame is not cut short.
fn the_coverage_views_draw_clean_in_both_themes() {
    for src in [
        include_str!("../../../corpus/sprint-board.view"),
        include_str!("../../../corpus/storage-plan.view"),
    ] {
        for dark in [false, true] {
            let mut s = theme_support::Shown::new(src, dark);
            assert!(s.codes().is_empty(), "dark {dark}: {:?}", s.codes());
            assert!(!s.truncated(), "dark {dark}: frame cut short");
        }
    }
}

fn main() {
    run(&[
        (
            "gap_on_one_axis_spaces_one_axis",
            gap_on_one_axis_spaces_one_axis,
        ),
        (
            "padding_on_each_side_moves_the_child",
            padding_on_each_side_moves_the_child,
        ),
        (
            "width_and_height_size_the_box",
            width_and_height_size_the_box,
        ),
        (
            "flex_behaviour_shares_the_row",
            flex_behaviour_shares_the_row,
        ),
        (
            "cross_axis_alignment_places_the_child",
            cross_axis_alignment_places_the_child,
        ),
        (
            "main_axis_alignment_places_the_child",
            main_axis_alignment_places_the_child,
        ),
        (
            "grid_columns_and_span_lay_out_cells",
            grid_columns_and_span_lay_out_cells,
        ),
        (
            "text_size_and_weight_change_the_text",
            text_size_and_weight_change_the_text,
        ),
        ("truncate_keeps_one_line", truncate_keeps_one_line),
        ("border_is_one_pixel", border_is_one_pixel),
        ("height_words_set_the_height", height_words_set_the_height),
        (
            "the_coverage_views_draw_clean_in_both_themes",
            the_coverage_views_draw_clean_in_both_themes,
        ),
    ]);
}
