// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `disabled`, `min`, `max`, `step` and `placeholder` of the form controls in a hidden
//! window: a disabled control takes no press and no key and keeps its value; a number field
//! and a slider step by `step` and hold their value between `min` and `max`, in decimals.
//!
//! The UI platform must be created on the main thread, so this file has its own `main`.

mod field_support;
mod runner;

use field_support::*;
use ui::{ElementId, Role};

fn view(local: &str, body: &str) -> String {
    format!("<View version=\"0.1\" local={{{{ {local} }}}}>{body}</View>")
}

/// The centre of the `nth` number field's up (`increment`) or down button.
fn step_button(s: &mut Shown, name: &'static str, nth: usize) -> ui::Point<ui::Pixels> {
    s.window(move |w, _| {
        let all = w.find_all_by_role(Role::Button);
        let b = all
            .iter()
            .filter(|b| b.path().last() == Some(&ElementId::Name(name.into())))
            .nth(nth)
            .cloned();
        b.expect("the step button").bounds().center()
    })
}

fn click_at(s: &mut Shown, at: ui::Point<ui::Pixels>) {
    s.move_to(at, None);
    s.down(at);
    s.up(at);
    s.frames();
}

fn the_step_buttons_add_and_take_the_step() {
    let mut s = Shown::of(view(
        "n: 5",
        "<NumberInput bind={local.n} step={2} max={8} />",
    ));
    let up = step_button(&mut s, "increment", 0);
    click_at(&mut s, up);
    assert_eq!(s.local("n"), Value::Num(7.0));
    assert_eq!(s.text("NumberInput", 0), "7");
    // Held to `max`.
    click_at(&mut s, up);
    assert_eq!(s.local("n"), Value::Num(8.0));
    let down = step_button(&mut s, "decrement", 0);
    click_at(&mut s, down);
    assert_eq!(s.local("n"), Value::Num(6.0));
}

fn the_arrow_keys_step_a_focused_number_field() {
    let mut s = Shown::of(view(
        "n: 5",
        "<NumberInput bind={local.n} step={5} min={0} max={12} />",
    ));
    s.focus("NumberInput", 0);
    s.key("up");
    assert_eq!(s.local("n"), Value::Num(10.0));
    s.key("up");
    assert_eq!(s.local("n"), Value::Num(12.0));
    s.key("down");
    assert_eq!(s.local("n"), Value::Num(7.0));
    s.key("down");
    s.key("down");
    assert_eq!(s.local("n"), Value::Num(0.0));
}

fn decimal_steps_of_a_number_field_do_not_drift() {
    let mut s = Shown::of(view("n: 0", "<NumberInput bind={local.n} step={0.1} />"));
    s.focus("NumberInput", 0);
    for _ in 0..3 {
        s.key("up");
    }
    assert_eq!(s.local("n"), Value::Num(0.3));
    assert_eq!(s.text("NumberInput", 0), "0.3");
}

fn a_step_that_is_no_positive_number_is_one() {
    for step in ["0", "0 - 2", "1 / 0", "0 / 0", "\"x\""] {
        let mut s = Shown::of(view(
            "n: 5",
            &format!("<NumberInput bind={{local.n}} step={{{step}}} />"),
        ));
        s.focus("NumberInput", 0);
        s.key("up");
        assert_eq!(s.local("n"), Value::Num(6.0), "step={{{step}}}");
        s.key("down");
        s.key("down");
        assert_eq!(s.local("n"), Value::Num(4.0), "step={{{step}}}");
    }
}

fn a_step_finer_than_ten_decimals_still_steps() {
    let mut s = Shown::of(view(
        "n: 0",
        "<NumberInput bind={local.n} step={0.00000000001} />",
    ));
    s.focus("NumberInput", 0);
    s.key("up");
    assert_eq!(s.local("n"), Value::Num(0.00000000001));
    // The field shows at most ten decimals.
    assert_eq!(s.text("NumberInput", 0), "0");
    s.key("up");
    assert_eq!(s.local("n"), Value::Num(0.00000000001 + 0.00000000001));
    assert_eq!(s.text("NumberInput", 0), "0");
}

fn a_noisy_value_steps_back_to_the_steps_decimals() {
    let mut s = Shown::of(view("n: 0", "<NumberInput bind={local.n} step={0.1} />"));
    s.set("local.n", Value::Num(0.1 + 0.2));
    assert_eq!(s.local("n"), Value::Num(0.1 + 0.2));
    s.focus("NumberInput", 0);
    s.key("up");
    assert_eq!(s.local("n"), Value::Num(0.4));
    assert_eq!(s.text("NumberInput", 0), "0.4");
}

fn decimal_steps_through_the_buttons_and_off_the_grid() {
    let mut s = Shown::of(view("n: 0", "<NumberInput bind={local.n} step={0.1} />"));
    let up = step_button(&mut s, "increment", 0);
    for _ in 0..3 {
        click_at(&mut s, up);
    }
    assert_eq!(s.local("n"), Value::Num(0.3));
    assert_eq!(s.text("NumberInput", 0), "0.3");
    // A value off the step grid moves by the step from where it is.
    let mut s = Shown::of(view("n: 0.25", "<NumberInput bind={local.n} step={0.1} />"));
    let up = step_button(&mut s, "increment", 0);
    click_at(&mut s, up);
    assert_eq!(s.local("n"), Value::Num(0.35));
    let down = step_button(&mut s, "decrement", 0);
    click_at(&mut s, down);
    click_at(&mut s, down);
    assert_eq!(s.local("n"), Value::Num(0.15));
}

fn a_disabled_number_field_takes_no_keys_and_no_press() {
    let mut s = Shown::of(view(
        "n: 5, runs: 0",
        "<NumberInput bind={local.n} disabled onChange={set(local.runs, local.runs + 1)} />",
    ));
    s.focus("NumberInput", 0);
    s.key("up");
    s.type_text("9");
    let up = step_button(&mut s, "increment", 0);
    click_at(&mut s, up);
    assert_eq!(s.local("n"), Value::Num(5.0));
    assert_eq!(s.local("runs"), Value::Num(0.0));
    // The value still follows the state.
    s.set("local.n", Value::Num(6.0));
    assert_eq!(s.text("NumberInput", 0), "6");
}

fn a_slider_shows_its_value_held_to_min_and_max() {
    let mut s = Shown::of(view(
        "a: 99, b: null, c: \"x\", d: 3",
        "<Slider bind={local.a} min={10} max={20} /><Slider bind={local.b} min={10} max={20} /><Slider bind={local.c} min={10} max={20} /><Slider bind={local.d} />",
    ));
    let shown: Vec<String> = (0..4).map(|i| s.shown("Slider", i)).collect();
    assert_eq!(shown, ["20", "10", "10", "3"]);
    // Drawing does not write the state.
    assert_eq!(s.local("a"), Value::Num(99.0));
    assert_eq!(s.local("b"), Value::Null);
    // Crossed bounds are swapped, not a failure.
    let mut odd = Shown::of(view("n: 5", "<Slider bind={local.n} min={20} max={10} />"));
    assert_eq!(odd.shown("Slider", 0), "10");
}

fn the_keys_move_a_slider_by_its_step_within_its_range() {
    let mut s = Shown::of(view(
        "n: 50",
        "<Slider bind={local.n} min={10} max={60} step={5} label=\"Seats\" />",
    ));
    s.tab();
    for (key, want) in [
        ("right", 55.0),
        ("right", 60.0),
        ("right", 60.0),
        ("left", 55.0),
        ("home", 10.0),
        ("left", 10.0),
        ("end", 60.0),
    ] {
        s.key(key);
        assert_eq!(s.local("n"), Value::Num(want), "{key}");
    }
}

fn a_slider_with_decimal_steps_stores_decimal_values() {
    let mut s = Shown::of(view(
        "n: 0",
        "<Slider bind={local.n} min={0} max={1} step={0.1} />",
    ));
    s.tab();
    for _ in 0..3 {
        s.key("right");
    }
    assert_eq!(s.local("n"), Value::Num(0.3));
    assert_eq!(s.shown("Slider", 0), "0.3");
}

fn a_slider_off_its_grid_or_with_an_inexact_bound_stores_grid_values() {
    // A value off the grid moves by a step, then onto the nearest grid value counted from
    // `min`: 0.23 and Right is 0.33, which is stored as 0.3.
    let mut s = Shown::of(view(
        "n: 0.23",
        "<Slider bind={local.n} min={0} max={1} step={0.1} />",
    ));
    s.tab();
    s.key("right");
    assert_eq!(s.local("n"), Value::Num(0.3));
    // A `min` with no exact decimals: values are `min` plus whole steps, in 64 bits.
    let mut s = Shown::of(view(
        "n: null",
        "<Slider bind={local.n} min={1 / 3} max={10} step={1} />",
    ));
    s.tab();
    s.key("right");
    assert_eq!(s.local("n"), Value::Num(1.0 / 3.0 + 1.0));
    s.key("end");
    assert_eq!(s.local("n"), Value::Num(10.0));
}

fn a_disabled_slider_takes_no_keys() {
    let mut s = Shown::of(view(
        "n: 50, runs: 0",
        "<Slider bind={local.n} disabled onChange={set(local.runs, local.runs + 1)} />",
    ));
    s.tab();
    s.key("right");
    s.key("end");
    assert_eq!(s.local("n"), Value::Num(50.0));
    assert_eq!(s.local("runs"), Value::Num(0.0));
}

/// Given a disabled segmented control and one that is not, both bound to "a", when the
/// reader presses the second segment of each and then tries the keys on the disabled one,
/// then only the enabled one changes; the disabled one draws its segments as disabled.
fn a_disabled_segmented_control_takes_no_press_and_no_key() {
    let mut s = Shown::of(view(
        "v: \"a\", w: \"a\", runs: 0",
        "<SegmentedControl bind={local.v} options={[\"a\", \"b\"]} disabled onChange={set(local.runs, local.runs + 1)} /><SegmentedControl bind={local.w} options={[\"a\", \"b\"]} />",
    ));
    s.press_part("SegmentedControl", 0, 1usize);
    s.press_part("SegmentedControl", 1, 1usize);
    assert_eq!(s.local("v"), Value::str("a"));
    assert_eq!(
        s.local("w"),
        Value::str("b"),
        "the enabled one takes the press"
    );
    s.tab();
    for key in ["right", "end", "space", "enter"] {
        s.key(key);
    }
    assert_eq!(s.local("v"), Value::str("a"));
    assert_eq!(s.local("runs"), Value::Num(0.0));
    for part in 0..2usize {
        let seg = s.snap_part("SegmentedControl", 0, part);
        assert_eq!(seg.disabled(), Some(true), "segment {part}");
        let on = s.snap_part("SegmentedControl", 1, part);
        assert_ne!(on.disabled(), Some(true), "enabled segment {part}");
    }
}

fn combo(s: &mut Shown, nth: usize) -> ElementSnapshot {
    s.window(move |w, _| w.find_all_by_role(Role::ComboBox)[nth].clone())
}

fn a_disabled_select_does_not_open() {
    let mut s = Shown::of(view(
        "v: \"a\", runs: 0",
        "<Select bind={local.v} options={[\"a\", \"b\"]} disabled onChange={set(local.runs, local.runs + 1)} />",
    ));
    let eid = combo(&mut s, 0).path().last().cloned().expect("id");
    s.window(move |w, cx| w.click(eid, cx));
    s.key("down");
    s.key("enter");
    assert_eq!(s.local("v"), Value::str("a"));
    assert_eq!(s.local("runs"), Value::Num(0.0));
    let c = combo(&mut s, 0);
    assert_eq!(c.disabled(), Some(true));
    assert_ne!(c.expanded(), Some(true));
}

fn date_picker(s: &mut Shown, nth: usize) -> ElementId {
    let (id, pane) = (s.node("DatePicker", nth), s.pane.clone());
    let state =
        s.cx.update(|cx| pane.read(cx).date_picker(id).expect("date picker"));
    ElementId::from(("date-picker", state.entity_id()))
}

fn a_disabled_date_picker_does_not_open() {
    let mut s = Shown::of(view(
        "d: \"2026-03-04\", runs: 0",
        "<DatePicker bind={local.d} disabled onChange={set(local.runs, local.runs + 1)} />",
    ));
    let eid = date_picker(&mut s, 0);
    s.window({
        let eid = eid.clone();
        move |w, cx| w.click(eid, cx)
    });
    let snap = s.window(move |w, _| w.find(eid));
    assert_ne!(snap.expanded(), Some(true), "the calendar stays closed");
    assert!(
        s.window(|w, _| w.try_find_by_label("2026-03-05").is_none()),
        "no day can be pressed"
    );
    assert_eq!(s.local("runs"), Value::Num(0.0));
    assert_eq!(s.shown("DatePicker", 0), "2026-03-04");
}

/// A hash of the window's pixels: two views drawn alike give the same number.
fn picture(s: &mut Shown) -> u64 {
    let img = s.cx.capture_screenshot(s.h).expect("capture");
    img.pixels().fold(17u64, |h, p| {
        h.wrapping_mul(1_000_003)
            .wrapping_add(u64::from(u32::from_le_bytes(p.0)))
    })
}

fn a_date_picker_shows_its_placeholder_only_while_empty() {
    let with = |p: &str| {
        Shown::of(view(
            "d: null",
            &format!("<DatePicker bind={{local.d}} placeholder=\"{p}\" />"),
        ))
    };
    let (mut a, mut b) = (with("Pick a day"), with("When?"));
    // While empty each draws its own placeholder, and nothing is stored or shown as a value.
    assert_ne!(picture(&mut a), picture(&mut b), "the placeholder is drawn");
    assert_eq!(a.shown("DatePicker", 0), "");
    let eid = date_picker(&mut a, 0);
    let snap = a.window({
        let eid = eid.clone();
        move |w, _| w.find(eid)
    });
    assert_eq!(snap.value(), None);
    assert_eq!(a.local("d"), Value::Null);
    // With a day the placeholder is gone: both draw alike.
    a.set("local.d", Value::str("2026-03-04"));
    b.set("local.d", Value::str("2026-03-04"));
    assert_eq!(a.shown("DatePicker", 0), "2026-03-04");
    assert_eq!(
        picture(&mut a),
        picture(&mut b),
        "the placeholder is hidden"
    );
    assert_eq!(a.local("d"), Value::str("2026-03-04"));
}

/// Press a star of a `Rating` that stands alone in the view. The library does not register
/// the stars for lookup, so they are pressed by position: each a 16-pixel icon in a 2-pixel
/// margin, after the view's padding.
fn press_star(s: &mut Shown, star: usize) {
    let at = ui::point(ui::px(16. + 20. * star as f32 + 10.), ui::px(26.));
    s.window(move |window, cx| window.drag(at, at, cx));
}

fn a_disabled_rating_takes_no_press() {
    let mut on = Shown::of(view("r: 2", "<Rating bind={local.r} />"));
    press_star(&mut on, 3);
    assert_eq!(
        on.local("r"),
        Value::Num(4.0),
        "the same press on one that is not"
    );
    let mut s = Shown::of(view(
        "r: 2, runs: 0",
        "<Rating bind={local.r} disabled onChange={set(local.runs, local.runs + 1)} />",
    ));
    press_star(&mut s, 3);
    assert_eq!(s.local("r"), Value::Num(2.0));
    assert_eq!(s.local("runs"), Value::Num(0.0));
    assert_eq!(s.shown("Rating", 0), "2");
}

fn main() {
    runner::run(
        "field_limits",
        &[
            (
                "the_step_buttons_add_and_take_the_step",
                the_step_buttons_add_and_take_the_step,
            ),
            (
                "the_arrow_keys_step_a_focused_number_field",
                the_arrow_keys_step_a_focused_number_field,
            ),
            (
                "decimal_steps_of_a_number_field_do_not_drift",
                decimal_steps_of_a_number_field_do_not_drift,
            ),
            (
                "a_step_that_is_no_positive_number_is_one",
                a_step_that_is_no_positive_number_is_one,
            ),
            (
                "a_step_finer_than_ten_decimals_still_steps",
                a_step_finer_than_ten_decimals_still_steps,
            ),
            (
                "a_noisy_value_steps_back_to_the_steps_decimals",
                a_noisy_value_steps_back_to_the_steps_decimals,
            ),
            (
                "decimal_steps_through_the_buttons_and_off_the_grid",
                decimal_steps_through_the_buttons_and_off_the_grid,
            ),
            (
                "a_disabled_number_field_takes_no_keys_and_no_press",
                a_disabled_number_field_takes_no_keys_and_no_press,
            ),
            (
                "a_slider_shows_its_value_held_to_min_and_max",
                a_slider_shows_its_value_held_to_min_and_max,
            ),
            (
                "the_keys_move_a_slider_by_its_step_within_its_range",
                the_keys_move_a_slider_by_its_step_within_its_range,
            ),
            (
                "a_slider_with_decimal_steps_stores_decimal_values",
                a_slider_with_decimal_steps_stores_decimal_values,
            ),
            (
                "a_slider_off_its_grid_or_with_an_inexact_bound_stores_grid_values",
                a_slider_off_its_grid_or_with_an_inexact_bound_stores_grid_values,
            ),
            (
                "a_disabled_slider_takes_no_keys",
                a_disabled_slider_takes_no_keys,
            ),
            (
                "a_disabled_segmented_control_takes_no_press_and_no_key",
                a_disabled_segmented_control_takes_no_press_and_no_key,
            ),
            (
                "a_disabled_select_does_not_open",
                a_disabled_select_does_not_open,
            ),
            (
                "a_disabled_date_picker_does_not_open",
                a_disabled_date_picker_does_not_open,
            ),
            (
                "a_date_picker_shows_its_placeholder_only_while_empty",
                a_date_picker_shows_its_placeholder_only_while_empty,
            ),
            (
                "a_disabled_rating_takes_no_press",
                a_disabled_rating_takes_no_press,
            ),
        ],
    );
}
