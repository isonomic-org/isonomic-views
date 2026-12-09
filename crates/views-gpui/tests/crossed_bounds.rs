// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! A `NumberInput` and a `Slider` whose `min` is above their `max`: the control is drawn and
//! takes input between the swapped bounds, nothing fails, and the writer is told which limit
//! is wrong. Constant bounds are told by the validator, computed ones while the control is
//! drawn; the warning goes when the bounds are in order again or the control is hidden.
//!
//! The UI platform must be created on the main thread, so this file has its own `main`.

mod field_support;
mod runner;

use field_support::*;

fn view(local: &str, body: &str) -> String {
    format!("<View version=\"0.1\" local={{{{ {local} }}}}>{body}</View>")
}

/// The messages of the `bad-value` warnings and errors, in order.
fn bad_values(s: &mut Shown) -> Vec<String> {
    s.diagnostics()
        .into_iter()
        .filter(|d| d.code == "bad-value")
        .map(|d| d.message)
        .collect()
}

/// Given a number field written with `min={10}` and `max={5}`, when the reader writes 7 and
/// steps up, then nothing fails and the state holds a number between the swapped bounds.
fn a_number_field_with_min_above_max_steps_between_them() {
    let mut s = Shown::of(view(
        "n: 1",
        "<NumberInput bind={local.n} min={10} max={5} />",
    ));
    s.write("NumberInput", 0, "7");
    assert_eq!(s.local("n"), Value::Num(7.0));
    s.key("up");
    assert_eq!(s.local("n"), Value::Num(8.0));
    s.write("NumberInput", 0, "50");
    assert_eq!(s.local("n"), Value::Num(10.0));
    s.key("up");
    assert_eq!(s.local("n"), Value::Num(10.0));
}

/// Given a slider written with `min={20}` and `max={10}`, when it is drawn, then it is drawn
/// and shows its value held to the swapped range.
fn a_slider_with_min_above_max_is_drawn() {
    let mut s = Shown::of(view("n: 5", "<Slider bind={local.n} min={20} max={10} />"));
    assert!(s.is_drawn("Slider", 0));
    assert_eq!(s.shown("Slider", 0), "10");
    assert_eq!(s.local("n"), Value::Num(5.0));
}

/// Given constant bounds the wrong way round, when the view is shown, then one warning names
/// both limits: the validator's, not a second one from the drawing.
fn constant_crossed_bounds_are_told_once() {
    for tag in ["NumberInput", "Slider"] {
        let mut s = Shown::of(view(
            "n: 5",
            &format!("<{tag} bind={{local.n}} min={{10}} max={{1}} />"),
        ));
        assert_eq!(bad_values(&mut s), ["max: min 10 is above max 1"], "{tag}");
    }
}

/// Given bounds computed from the state that cross, when the control is drawn, then a
/// warning names both limits; when the state puts them in order, or hides the control, the
/// warning goes.
fn computed_crossed_bounds_are_told_while_drawn() {
    for tag in ["NumberInput", "Slider"] {
        let mut s = Shown::of(view(
            "n: 5, lo: 10, hi: 1, on: true",
            &format!(
                "<If when={{local.on}}><{tag} bind={{local.n}} min={{local.lo}} max={{local.hi}} /></If>"
            ),
        ));
        assert!(s.is_drawn(tag, 0), "{tag}");
        assert_eq!(bad_values(&mut s), ["max: min 10 is above max 1"], "{tag}");
        let d = s.diagnostics().into_iter().find(|d| d.code == "bad-value");
        assert_eq!(d.and_then(|d| d.node), Some(s.node(tag, 0)), "{tag}");
        s.set("local.hi", Value::Num(20.0));
        assert!(bad_values(&mut s).is_empty(), "{tag}: in order");
        s.set("local.hi", Value::Num(2.0));
        assert_eq!(bad_values(&mut s), ["max: min 10 is above max 2"], "{tag}");
        s.set("local.on", Value::Bool(false));
        assert!(bad_values(&mut s).is_empty(), "{tag}: hidden");
    }
}

/// Given a number field with crossed computed bounds whose `onChange` hides it, when the
/// reader writes a number, then the field is gone and so is its warning: an input handler
/// reads the bounds without keeping the warning alive.
fn a_control_hidden_by_its_change_keeps_no_warning() {
    let mut s = Shown::of(view(
        "n: 5, lo: 10, hi: 1, on: true",
        "<If when={local.on}><NumberInput bind={local.n} min={local.lo} max={local.hi} onChange={set(local.on, false)} /></If>",
    ));
    assert_eq!(bad_values(&mut s), ["max: min 10 is above max 1"]);
    s.write("NumberInput", 0, "7");
    assert_eq!(s.local("on"), Value::Bool(false));
    s.frame();
    assert!(bad_values(&mut s).is_empty(), "{:?}", bad_values(&mut s));
}

fn main() {
    runner::run(
        "crossed_bounds",
        &[
            (
                "a_number_field_with_min_above_max_steps_between_them",
                a_number_field_with_min_above_max_steps_between_them,
            ),
            (
                "a_slider_with_min_above_max_is_drawn",
                a_slider_with_min_above_max_is_drawn,
            ),
            (
                "constant_crossed_bounds_are_told_once",
                constant_crossed_bounds_are_told_once,
            ),
            (
                "computed_crossed_bounds_are_told_while_drawn",
                computed_crossed_bounds_are_told_while_drawn,
            ),
            (
                "a_control_hidden_by_its_change_keeps_no_warning",
                a_control_hidden_by_its_change_keeps_no_warning,
            ),
        ],
    );
}
