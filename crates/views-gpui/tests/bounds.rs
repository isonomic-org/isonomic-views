// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Headless UI tests for numeric controls whose `min` and `max` are crossed or are not
//! numbers: the slider is drawn and a typed number is stored, neither panics.
//!
//! Like `live.rs`, this file has its own `main`: the UI platform must be created on the main
//! thread.

#[path = "layout_support/mod.rs"]
mod layout_support;

use layout_support::{Shown, check_codes, run};
use ui::component::input::InputEvent;
use views_expr::Value;

fn slider(lo: &str, hi: &str) -> String {
    format!(
        "<View version=\"0.1\" local={{{{ x: 3, lo: 10, hi: 1 }}}}><Slider bind={{local.x}} min={{{lo}}} max={{{hi}}} /></View>"
    )
}

/// The slider's range as its state holds it.
fn range(s: &mut Shown) -> (f32, f32, f32) {
    let id = s.node("Slider", 0);
    let pane = s.pane.clone();
    s.cx.update(|cx| {
        let state = pane.read(cx).slider(id).expect("slider state");
        let st = state.read(cx);
        (st.min_value(), st.max_value(), st.value().start())
    })
}

/// Given a `Slider` with `min` above `max`, written or computed, when it is drawn, then the
/// bounds are swapped and the value lies between them.
fn a_slider_with_crossed_bounds_swaps_them() {
    for (lo, hi) in [("10", "1"), ("local.lo", "local.hi")] {
        let mut s = Shown::open(&slider(lo, hi), 720., 400.);
        assert_eq!(range(&mut s), (1.0, 10.0, 3.0), "{lo} {hi}");
    }
}

/// Given a `Slider` whose bound is NaN, infinite or text, when it is drawn, then that bound
/// is the default one.
fn a_slider_bound_that_is_not_a_number_is_no_bound() {
    for (lo, hi, want) in [
        ("num(\"NaN\")", "5", (0.0, 5.0)),
        ("0", "num(\"NaN\")", (0.0, 100.0)),
        ("\"NaN\"", "\"abc\"", (0.0, 100.0)),
        ("1 / 0", "-1e999", (0.0, 100.0)),
        ("200", "num(\"NaN\")", (100.0, 200.0)),
    ] {
        let mut s = Shown::open(&slider(lo, hi), 720., 400.);
        let (min, max, _) = range(&mut s);
        assert_eq!((min, max), want, "{lo} {hi}");
    }
}

/// Given a `Slider` bound to NaN and stepped by 0, when it is drawn, then it shows its low end.
fn a_slider_with_a_nan_value_and_no_step_draws() {
    let src = "<View version=\"0.1\" local={{ x: 1 }}><Slider bind={num(\"NaN\")} min={2} max={9} step={0} /></View>";
    let mut s = Shown::open(src, 720., 400.);
    assert_eq!(range(&mut s), (2.0, 9.0, 2.0));
}

/// Given a `NumberInput` with `min` above `max`, when 50 and then 5 are typed and Enter is
/// pressed, then each is stored clamped to the swapped range.
fn a_number_input_with_crossed_bounds_clamps_to_them() {
    let src = "<View version=\"0.1\" local={{ x: 3 }}><NumberInput bind={local.x} min={10} max={1} /></View>";
    let mut s = Shown::open(src, 720., 400.);
    let id = s.node("NumberInput", 0);
    for (typed, want) in [("50", 10.0), ("5", 5.0), ("-4", 1.0)] {
        let pane = s.pane.clone();
        s.window(move |window, cx| {
            let input = pane.read(cx).input(id).expect("input");
            input.update(cx, |st, cx| {
                st.focus(window, cx);
                st.set_value(typed, window, cx);
                cx.emit(InputEvent::Change);
            });
        });
        s.press("enter");
        assert_eq!(s.get(&["local", "x"]), Value::Num(want), "typed {typed}");
    }
}

/// Given a `NumberInput` whose `max` is NaN, when 1e6 is typed and Enter pressed, then it is
/// stored as typed.
fn a_number_input_with_a_nan_bound_ignores_it() {
    let src = "<View version=\"0.1\" local={{ x: 3 }}><NumberInput bind={local.x} min={0} max={num(\"NaN\")} /></View>";
    let mut s = Shown::open(src, 720., 400.);
    let id = s.node("NumberInput", 0);
    let pane = s.pane.clone();
    s.window(move |window, cx| {
        let input = pane.read(cx).input(id).expect("input");
        input.update(cx, |st, cx| {
            st.focus(window, cx);
            st.set_value("1000000", window, cx);
            cx.emit(InputEvent::Change);
        });
    });
    s.press("enter");
    assert_eq!(s.get(&["local", "x"]), Value::Num(1e6));
}

/// Given constant bounds the wrong way round, when the view is checked, then it says so; in
/// order, or computed, it says nothing.
fn crossed_constant_bounds_are_reported() {
    for tag in ["Slider", "NumberInput"] {
        let src = |lo: &str, hi: &str| {
            format!(
                "<View version=\"0.1\" local={{{{ x: 3 }}}}><{tag} bind={{local.x}} min={lo} max={hi} /></View>"
            )
        };
        for (lo, hi) in [("{10}", "{1}"), ("\"10\"", "\"1\""), ("{10}", "\"-2\"")] {
            let codes = check_codes(&src(lo, hi));
            assert!(
                codes.contains(&"bad-value".to_string()),
                "{tag} {lo} {hi}: {codes:?}"
            );
        }
        for (lo, hi) in [("{1}", "{10}"), ("{5}", "{5}"), ("{local.x}", "{1}")] {
            let codes = check_codes(&src(lo, hi));
            assert!(
                !codes.contains(&"bad-value".to_string()),
                "{tag} {lo} {hi}: {codes:?}"
            );
        }
    }
}

fn main() {
    run(
        "bounds",
        &[
            (
                "a_slider_with_crossed_bounds_swaps_them",
                a_slider_with_crossed_bounds_swaps_them,
            ),
            (
                "a_slider_bound_that_is_not_a_number_is_no_bound",
                a_slider_bound_that_is_not_a_number_is_no_bound,
            ),
            (
                "a_slider_with_a_nan_value_and_no_step_draws",
                a_slider_with_a_nan_value_and_no_step_draws,
            ),
            (
                "a_number_input_with_crossed_bounds_clamps_to_them",
                a_number_input_with_crossed_bounds_clamps_to_them,
            ),
            (
                "a_number_input_with_a_nan_bound_ignores_it",
                a_number_input_with_a_nan_bound_ignores_it,
            ),
            (
                "crossed_constant_bounds_are_reported",
                crossed_constant_bounds_are_reported,
            ),
        ],
    );
}
