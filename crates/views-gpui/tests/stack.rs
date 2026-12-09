// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Layout tests for `Stack` (overlapping children placed by a `place-*` class,
//! the topmost taking a press), `aspect-*` classes from the list of `Image ratio`, and
//! `min-h-*` and `max-h-*` from the size steps. Buttons serve as markers.
//!
//! Like `live.rs`, this file has its own `main`: the UI platform must be created on the main
//! thread.

#[path = "layout_support/mod.rs"]
mod layout_support;

use layout_support::{Shown, check_codes, f, run};
use views_catalog::Type;
use views_expr::Value;

/// A stack whose base is 192 by 96 px with a button at its top-left, and a placed badge.
fn stack(place: &str) -> String {
    format!(
        r#"<Stack><Col class="w-48 h-24"><Button>base</Button></Col><Col class="place-{place}"><Button>tag</Button></Col></Stack>"#
    )
}

/// Given a `Stack` with a base and a child marked
/// `class="place-top-end"`, when the view is checked, then there is no diagnostic.
fn a_stack_with_a_placed_child_validates() {
    let codes = check_codes(&format!(
        r#"<View version="0.1">{}</View>"#,
        stack("top-end")
    ));
    assert!(codes.is_empty(), "{codes:?}");
}

/// Given a `Stack` whose first child is 192 by 96 px and whose
/// second is placed `top-end`, when it is drawn, then the second sits on the first's
/// top-right corner: same top, right edges together.
fn a_badge_sits_on_the_corner_of_the_base() {
    let mut s = Shown::open(
        &format!(r#"<View version="0.1">{}</View>"#, stack("top-end")),
        600.,
        400.,
    );
    let (base, tag) = (s.bounds("Button", 0), s.bounds("Button", 1));
    assert!(
        (f(tag.origin.y) - f(base.origin.y)).abs() <= 1.,
        "tops {} and {}",
        f(tag.origin.y),
        f(base.origin.y)
    );
    let right = f(base.origin.x) + 192.;
    assert!(
        (f(tag.right()) - right).abs() <= 1.,
        "right edge {}",
        f(tag.right())
    );
}

/// Given a `Stack` of two buttons, the later one wider so it covers
/// the centre of the earlier one, when the reader presses at the centre of the earlier one,
/// then the later (topmost) button's action runs.
fn the_topmost_child_wins_a_press() {
    let mut s = Shown::open(
        r#"<View version="0.1" local={{ n: 0 }}><Stack><Button onClick={set(local.n, 1)}>under</Button><Button onClick={set(local.n, 2)}>over it all, wide enough to cover</Button></Stack></View>"#,
        600.,
        400.,
    );
    let under = s.eid("Button", 0);
    s.click(under);
    assert_eq!(s.get(&["local", "n"]), Value::Num(2.0));
}

/// Given a `Stack` for each of the nine places (top, centre and
/// bottom by start, centre and end), when each is drawn, then the badge's left, centre or
/// right lines up with the base's, and its top, middle or bottom likewise.
fn every_place_aligns_the_child() {
    let places = [
        ("top-start", 0, 0),
        ("top-center", 1, 0),
        ("top-end", 2, 0),
        ("center-start", 0, 1),
        ("center", 1, 1),
        ("center-end", 2, 1),
        ("bottom-start", 0, 2),
        ("bottom-center", 1, 2),
        ("bottom-end", 2, 2),
    ];
    let body: String = places.iter().map(|(p, _, _)| stack(p)).collect();
    let mut s = Shown::open(
        &format!(r#"<View version="0.1">{body}</View>"#),
        600.,
        2000.,
    );
    assert!(s.codes().is_empty(), "{:?}", s.codes());
    for (i, (place, h, v)) in places.iter().enumerate() {
        let (base, tag) = (s.bounds("Button", 2 * i), s.bounds("Button", 2 * i + 1));
        let (bx, by) = (f(base.origin.x), f(base.origin.y));
        let x = [
            f(tag.origin.x) - bx,
            f(tag.center().x) - bx - 96.,
            f(tag.right()) - bx - 192.,
        ];
        let y = [
            f(tag.origin.y) - by,
            f(tag.center().y) - by - 48.,
            f(tag.bottom()) - by - 96.,
        ];
        assert!(x[*h].abs() <= 1., "{place}: x off by {}", x[*h]);
        assert!(y[*v].abs() <= 1., "{place}: y off by {}", y[*v]);
    }
}

/// The ratios `Image ratio` accepts, from the catalog.
fn ratios() -> &'static [&'static str] {
    let p = views_catalog::component("Image")
        .and_then(|c| c.prop("ratio"))
        .expect("Image ratio");
    match p.ty {
        Type::Enum(list) => list,
        other => panic!("ratio is {other:?}"),
    }
}

/// Given every ratio `Image ratio` accepts, when each is written as
/// an `aspect-*` class, then it parses, and a ratio outside the list (`aspect-5/7`) does not.
fn aspect_classes_follow_the_image_ratio_list() {
    for r in ratios() {
        let word = format!("aspect-{r}");
        let (_, bad) = views_catalog::parse_class(&word);
        assert!(bad.is_empty(), "{word}");
    }
    let (_, bad) = views_catalog::parse_class("aspect-5/7");
    assert_eq!(bad, ["aspect-5/7"]);
}

/// The height a `Col` with `class` and one button is drawn at: from its button to the button
/// after it, less the view's 12 px gap.
fn col_height(class: &str, inner: usize) -> f32 {
    let buttons = "<Button>x</Button>".repeat(inner);
    let src = format!(
        r#"<View version="0.1"><Col class="{class}">{buttons}</Col><Button>after</Button></View>"#
    );
    let mut s = Shown::open(&src, 600., 900.);
    let codes = s.codes();
    assert!(codes.is_empty(), "{class}: {codes:?}");
    let (first, after) = (s.bounds("Button", 0), s.bounds("Button", inner));
    f(after.origin.y - first.origin.y) - 12.
}

/// Given a `Col class="w-48 aspect-16/9"`, when it is drawn, then
/// it is 108 px tall (192 px wide at 16 by 9).
fn an_aspect_class_holds_the_ratio() {
    let h = col_height("w-48 aspect-16/9", 1);
    assert!((h - 108.).abs() <= 1., "height {h}");
}

/// Given `min-h-24 max-h-12 min-h-96 max-h-128`, when parsed, then
/// none is a bad word, and `min-h-17` (not a size step) is.
fn min_and_max_height_parse_from_the_size_steps() {
    let (_, bad) = views_catalog::parse_class("min-h-24 max-h-12 min-h-96 max-h-128 min-h-17");
    assert_eq!(bad, ["min-h-17"]);
}

/// Given a `Col class="min-h-24"` holding one button and a
/// `Col class="max-h-12"` holding three, when drawn, then the first is 96 px tall (the
/// minimum held) and the second 48 px (capped).
fn min_height_holds_and_max_height_caps() {
    let min = col_height("min-h-24", 1);
    let max = col_height("max-h-12", 3);
    assert!((min - 96.).abs() <= 1., "min-h-24: {min}");
    assert!((max - 48.).abs() <= 1., "max-h-12: {max}");
}

/// Given a wide base button with a small badge button placed at its top end, when the reader
/// presses the base's middle, away from the badge, then the base's action runs: only the
/// badge itself covers what is under it.
fn the_base_takes_a_press_away_from_the_badge() {
    let mut s = Shown::open(
        r#"<View version="0.1" local={{ n: 0 }}><Stack><Button onClick={set(local.n, 1)}>a base wide enough to have a middle</Button><Col class="place-top-end"><Button onClick={set(local.n, 2)}>x</Button></Col></Stack></View>"#,
        600.,
        400.,
    );
    let base = s.eid("Button", 0);
    s.click(base);
    assert_eq!(s.get(&["local", "n"]), Value::Num(1.0));
    let badge = s.eid("Button", 1);
    s.click(badge);
    assert_eq!(s.get(&["local", "n"]), Value::Num(2.0));
}

fn main() {
    run(
        "lay-stack",
        &[
            (
                "a_stack_with_a_placed_child_validates",
                a_stack_with_a_placed_child_validates,
            ),
            (
                "a_badge_sits_on_the_corner_of_the_base",
                a_badge_sits_on_the_corner_of_the_base,
            ),
            (
                "the_topmost_child_wins_a_press",
                the_topmost_child_wins_a_press,
            ),
            (
                "the_base_takes_a_press_away_from_the_badge",
                the_base_takes_a_press_away_from_the_badge,
            ),
            ("every_place_aligns_the_child", every_place_aligns_the_child),
            (
                "aspect_classes_follow_the_image_ratio_list",
                aspect_classes_follow_the_image_ratio_list,
            ),
            (
                "an_aspect_class_holds_the_ratio",
                an_aspect_class_holds_the_ratio,
            ),
            (
                "min_and_max_height_parse_from_the_size_steps",
                min_and_max_height_parse_from_the_size_steps,
            ),
            (
                "min_height_holds_and_max_height_caps",
                min_height_holds_and_max_height_caps,
            ),
        ],
    );
}
