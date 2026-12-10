// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `Rating` in a hidden window: the keys that set it, the hover preview that stores
//! nothing, what a press on a lit star does, and how a value that is not a whole number of
//! stars within `max` is shown.
//!
//! The UI platform must be created on the main thread, so this file has its own `main`.

mod field_support;
mod runner;

use field_support::*;

fn view(local: &str, body: &str) -> String {
    format!("<View version=\"0.1\" local={{{{ {local} }}}}>{body}</View>")
}

/// The centre of star `star` (from 0) of a `Rating` that stands alone in the view. The
/// library does not register the stars for lookup, so they are found by position: each a
/// 16-pixel icon in a 2-pixel margin, after the view's padding.
fn star(star: usize) -> ui::Point<ui::Pixels> {
    ui::point(ui::px(16. + 20. * star as f32 + 10.), ui::px(26.))
}

fn press_star(s: &mut Shown, n: usize) {
    let at = star(n);
    s.window(move |window, cx| window.drag(at, at, cx));
}

/// Given a focused rating of five bound to 2, when the reader presses the arrows, Home, End
/// and digits, then Right and Up add a star, Left and Down take one, Home sets 0, End sets
/// 5, a digit sets that many stars, a digit above `max` sets `max`, and 0 clears it. Each
/// change runs `onChange` once.
fn the_keys_set_a_rating() {
    let mut s = Shown::of(view(
        "n: 2, runs: 0",
        "<Rating bind={local.n} onChange={set(local.runs, local.runs + 1)} />",
    ));
    s.tab();
    let steps = [
        ("right", 3.0),
        ("up", 4.0),
        ("left", 3.0),
        ("down", 2.0),
        ("end", 5.0),
        ("right", 5.0),
        ("home", 0.0),
        ("left", 0.0),
        ("4", 4.0),
        ("9", 5.0),
        ("0", 0.0),
        ("1", 1.0),
    ];
    for (key, want) in steps {
        s.key(key);
        assert_eq!(s.local("n"), Value::Num(want), "after {key}");
        assert_eq!(s.shown("Rating", 0), views_expr::fmt_num(want), "{key}");
    }
    // Two keys changed nothing: Right at 5 and Left at 0.
    assert_eq!(s.local("runs"), Value::Num((steps.len() - 2) as f64));
}

/// Given a rating of ten, when the reader presses End and then 7, then it holds 10 and 7.
fn the_keys_reach_every_star_of_a_long_rating() {
    let mut s = Shown::of(view("n: 0", "<Rating bind={local.n} max={10} />"));
    s.tab();
    s.key("end");
    assert_eq!(s.local("n"), Value::Num(10.0));
    s.key("7");
    assert_eq!(s.local("n"), Value::Num(7.0));
}

/// Given a disabled rating bound to 2, when the reader presses Tab, the arrows and a digit,
/// then it keeps 2.
fn a_disabled_rating_takes_no_key() {
    let mut s = Shown::of(view("n: 2", "<Rating bind={local.n} disabled />"));
    s.tab();
    for key in ["right", "end", "4", "0"] {
        s.key(key);
    }
    assert_eq!(s.local("n"), Value::Num(2.0));
}

/// Given a rating bound to 2, when the pointer moves over the fourth star and away again,
/// then the stored value stays 2 and `onChange` does not run: the lit preview is the hover
/// look only.
fn a_hover_previews_and_stores_nothing() {
    let mut s = Shown::of(view(
        "n: 2, runs: 0",
        "<Rating bind={local.n} onChange={set(local.runs, local.runs + 1)} />",
    ));
    s.move_to(star(3), None);
    assert_eq!(s.local("n"), Value::Num(2.0));
    assert_eq!(s.shown("Rating", 0), "2");
    s.move_to(ui::point(ui::px(400.), ui::px(400.)), None);
    assert_eq!(s.local("n"), Value::Num(2.0));
    assert_eq!(s.local("runs"), Value::Num(0.0));
}

/// Given a rating bound to 4, when the reader presses the fourth star (the current value),
/// then it does not clear: it lowers by one, to 3. A press on a lit star sets one below that
/// star, so the first star pressed at 1 clears the rating to 0, and a press on a star past
/// the value sets that star.
fn a_press_on_the_current_value_lowers_it_by_one() {
    let mut s = Shown::of(view("n: 4", "<Rating bind={local.n} />"));
    press_star(&mut s, 3);
    assert_eq!(s.local("n"), Value::Num(3.0));
    press_star(&mut s, 1);
    assert_eq!(s.local("n"), Value::Num(1.0), "a lit star below the last");
    press_star(&mut s, 0);
    assert_eq!(s.local("n"), Value::Num(0.0), "the one lit star clears it");
    press_star(&mut s, 4);
    assert_eq!(s.local("n"), Value::Num(5.0));
}

/// Given ratings of five bound to 3.5, 2.5, -1, 99, null, a text and a number written as
/// text, when they are drawn, then they show 4, 3, 0, 5, 0, 0 and 0: a number is rounded
/// half away from zero and held to 0 to `max`, anything else is 0, and the state is not
/// written.
fn odd_values_show_within_the_stars() {
    let mut s = Shown::of(view(
        r#"a: 3.5, b: 2.5, c: 0 - 1, d: 99, e: null, f: "x", g: "3""#,
        "<Rating bind={local.a} /><Rating bind={local.b} /><Rating bind={local.c} /><Rating bind={local.d} /><Rating bind={local.e} /><Rating bind={local.f} /><Rating bind={local.g} />",
    ));
    let shown: Vec<String> = (0..7).map(|i| s.shown("Rating", i)).collect();
    assert_eq!(shown, ["4", "3", "0", "5", "0", "0", "0"]);
    assert_eq!(s.local("a"), Value::Num(3.5));
    assert_eq!(s.local("c"), Value::Num(-1.0));
    assert_eq!(s.local("d"), Value::Num(99.0));
}

/// Given a rating bound to 3.5, when the reader presses Right, then it stores 5: the step
/// is from the 4 it shows.
fn a_key_steps_from_the_value_shown() {
    let mut s = Shown::of(view("n: 3.5", "<Rating bind={local.n} />"));
    s.tab();
    s.key("right");
    assert_eq!(s.local("n"), Value::Num(5.0));
}

/// Given ratings with `max` 0, -3, 99 and 3.5, when they are drawn bound to 99, then they
/// show 1, 1, 10 and 4: `max` is rounded and held to 1 to 10.
fn odd_max_values_are_held_to_one_to_ten() {
    let mut s = Shown::of(view(
        "n: 99",
        "<Rating bind={local.n} max={0} /><Rating bind={local.n} max={0 - 3} /><Rating bind={local.n} max={99} /><Rating bind={local.n} max={3.5} />",
    ));
    let shown: Vec<String> = (0..4).map(|i| s.shown("Rating", i)).collect();
    assert_eq!(shown, ["1", "1", "10", "4"]);
}

fn main() {
    runner::run(
        "rating",
        &[
            ("the_keys_set_a_rating", the_keys_set_a_rating),
            (
                "the_keys_reach_every_star_of_a_long_rating",
                the_keys_reach_every_star_of_a_long_rating,
            ),
            (
                "a_disabled_rating_takes_no_key",
                a_disabled_rating_takes_no_key,
            ),
            (
                "a_hover_previews_and_stores_nothing",
                a_hover_previews_and_stores_nothing,
            ),
            (
                "a_press_on_the_current_value_lowers_it_by_one",
                a_press_on_the_current_value_lowers_it_by_one,
            ),
            (
                "odd_values_show_within_the_stars",
                odd_values_show_within_the_stars,
            ),
            (
                "a_key_steps_from_the_value_shown",
                a_key_steps_from_the_value_shown,
            ),
            (
                "odd_max_values_are_held_to_one_to_ten",
                odd_max_values_are_held_to_one_to_ten,
            ),
        ],
    );
}
