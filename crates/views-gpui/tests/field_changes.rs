// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `onChange` of the form controls in a hidden window: it runs after the bound value was
//! written, once per changed value, with the new value as `event`, and not when the value
//! did not change. Also the editing keys inside a text field, which are the component
//! library's text input.
//!
//! The UI platform must be created on the main thread, so this file has its own `main`.

mod field_support;
mod runner;

use field_support::*;
use ui::{Focusable, Role};

fn view(local: &str, body: &str) -> String {
    format!("<View version=\"0.1\" local={{{{ {local} }}}}>{body}</View>")
}

/// `onChange` that records the bound value it sees beside `event`, to show the write comes
/// first.
const SEEN: &str = "onChange={append(local.seen, event); append(local.held, local.v)}";

fn text_field_and_area_run_on_change_once_per_changed_text() {
    for tag in ["TextField", "TextArea"] {
        let mut s = Shown::of(view(
            "v: \"\", seen: [], held: []",
            &format!("<{tag} bind={{local.v}} {SEEN} />"),
        ));
        s.focus(tag, 0);
        s.type_text("ab");
        // The same text written again is no change.
        s.write(tag, 0, "ab");
        assert_eq!(s.local("seen"), list(&["a", "ab"]), "{tag}");
        assert_eq!(s.local("held"), list(&["a", "ab"]), "{tag}: written first");
        // A write by an action is not the reader's change.
        s.set("local.v", Value::str("zz"));
        assert_eq!(s.local("seen"), list(&["a", "ab"]), "{tag}");
    }
}

/// A write by another control bound to the same path is not this control's change.
fn a_write_by_another_control_runs_nothing() {
    let mut s = Shown::of(view(
        "v: \"\", seen: [], held: []",
        &format!("<TextField bind={{local.v}} /><TextArea bind={{local.v}} {SEEN} />"),
    ));
    s.write("TextField", 0, "ab");
    assert_eq!(s.local("v"), Value::str("ab"));
    assert_eq!(s.text("TextArea", 0), "ab");
    assert_eq!(s.local("seen"), Value::list(vec![]));
}

/// The option 2 is the bound text "2": it shows as chosen, so choosing it again is no change.
fn a_choice_written_as_text_is_the_same_choice() {
    let mut s = Shown::of(view(
        "v: \"2\", w: \"2\", runs: 0",
        "<Select bind={local.v} options={[1, 2, 3]} onChange={set(local.runs, local.runs + 1)} /><SegmentedControl bind={local.w} options={[1, 2, 3]} onChange={set(local.runs, local.runs + 1)} />",
    ));
    assert_eq!(combo(&mut s, 0).value(), Some("2"));
    press_combo(&mut s, 0);
    s.key("enter");
    s.press_part("SegmentedControl", 0, 1usize);
    assert_eq!(s.local("runs"), Value::Num(0.0));
    assert_eq!(
        (s.local("v"), s.local("w")),
        (Value::str("2"), Value::str("2"))
    );
    // Another segment is a change, and stores the option's value.
    s.press_part("SegmentedControl", 0, 2usize);
    assert_eq!(s.local("w"), Value::Num(3.0));
    assert_eq!(s.local("runs"), Value::Num(1.0));
}

fn a_number_field_runs_on_change_with_the_number() {
    let mut s = Shown::of(view(
        "v: 0, seen: [], held: []",
        &format!("<NumberInput bind={{local.v}} max={{10}} {SEEN} />"),
    ));
    s.write("NumberInput", 0, "4");
    s.write("NumberInput", 0, "4");
    s.focus("NumberInput", 0);
    s.key("up");
    // A number past `max` is held to it, and `event` is the number stored.
    s.write("NumberInput", 0, "40");
    assert_eq!(s.local("seen"), nums(&[4.0, 5.0, 10.0]));
    assert_eq!(s.local("held"), nums(&[4.0, 5.0, 10.0]));
}

fn a_switch_runs_on_change_with_true_or_false() {
    let mut s = Shown::of(view(
        "v: false, seen: [], held: []",
        &format!("<Switch bind={{local.v}} label=\"Yearly\" {SEEN} />"),
    ));
    s.press("Switch", 0);
    s.press("Switch", 0);
    let both = Value::list(vec![Value::Bool(true), Value::Bool(false)]);
    assert_eq!(s.local("seen"), both);
    assert_eq!(s.local("held"), both);
    assert_eq!(s.local("v"), Value::Bool(false));
}

fn a_slider_runs_on_change_once_per_changed_value() {
    let mut s = Shown::of(view(
        "v: 0, seen: [], held: []",
        &format!("<Slider bind={{local.v}} label=\"Seats\" {SEEN} />"),
    ));
    s.tab();
    for key in ["right", "right", "end", "end"] {
        s.key(key);
    }
    assert_eq!(s.local("seen"), nums(&[1.0, 2.0, 100.0]));
    assert_eq!(s.local("held"), nums(&[1.0, 2.0, 100.0]));
}

/// The `nth` dropdown on screen, as assistive technology hears it. A select is registered
/// under the library's own ID, not the node's.
fn combo(s: &mut Shown, nth: usize) -> ElementSnapshot {
    s.window(move |w, _| w.find_all_by_role(Role::ComboBox)[nth].clone())
}

fn press_combo(s: &mut Shown, nth: usize) {
    let eid = combo(s, nth).path().last().cloned().expect("id");
    s.window(move |w, cx| w.click(eid, cx));
}

fn a_select_runs_on_change_for_a_new_choice_only() {
    let mut s = Shown::of(view(
        "v: \"b\", seen: [], held: []",
        &format!("<Select bind={{local.v}} options={{[\"a\", \"b\", \"c\"]}} {SEEN} />"),
    ));
    // Enter on the option already chosen changes nothing.
    press_combo(&mut s, 0);
    s.key("enter");
    assert_eq!(s.local("seen"), Value::list(vec![]));
    assert_eq!(s.local("v"), Value::str("b"));
    assert_ne!(combo(&mut s, 0).expanded(), Some(true), "closed");
    // A new choice from the keyboard is stored and told once.
    let mut s = Shown::of(view(
        "v: null, seen: [], held: []",
        &format!("<Select bind={{local.v}} options={{[\"a\", \"b\", \"c\"]}} {SEEN} />"),
    ));
    press_combo(&mut s, 0);
    s.key("down");
    s.key("down");
    s.key("enter");
    assert_eq!(s.local("v"), Value::str("b"));
    assert_eq!(s.local("seen"), list(&["b"]));
    assert_eq!(s.local("held"), list(&["b"]));
}

fn a_segmented_control_runs_on_change_for_a_new_segment_only() {
    let mut s = Shown::of(view(
        "v: \"a\", seen: [], held: []",
        &format!("<SegmentedControl bind={{local.v}} options={{[\"a\", \"b\", \"c\"]}} {SEEN} />"),
    ));
    s.press_part("SegmentedControl", 0, 0usize);
    assert_eq!(s.local("seen"), Value::list(vec![]));
    s.press_part("SegmentedControl", 0, 2usize);
    s.press_part("SegmentedControl", 0, 2usize);
    assert_eq!(s.local("v"), Value::str("c"));
    assert_eq!(s.local("seen"), list(&["c"]));
    assert_eq!(s.local("held"), list(&["c"]));
}

fn day(d: &str) -> Value {
    Value::Date(views_expr::parse_date(d).expect("date"))
}

/// Press a day in the open calendar, given as "YYYY-MM-DD".
fn press_day(s: &mut Shown, d: &str) {
    let at = s.window(|window, _| {
        let all = window.find_all_by_label(d);
        all.iter()
            .find(|e| e.visible())
            .expect("day")
            .bounds()
            .center()
    });
    s.window(|window, cx| window.drag(at, at, cx));
}

fn open_date(s: &mut Shown, nth: usize) {
    let (id, pane) = (s.node("DatePicker", nth), s.pane.clone());
    let state =
        s.cx.update(|cx| pane.read(cx).date_picker(id).expect("date picker"));
    let eid = ui::ElementId::from(("date-picker", state.entity_id()));
    s.window(move |w, cx| w.click(eid, cx));
}

fn a_date_picker_runs_on_change_with_the_day() {
    let mut s = Shown::of(view(
        "v: \"2026-03-04\", seen: [], held: []",
        &format!("<DatePicker bind={{local.v}} label=\"Day\" {SEEN} />"),
    ));
    open_date(&mut s, 0);
    press_day(&mut s, "2026-03-05");
    assert_eq!(s.local("v"), day("2026-03-05"));
    assert_eq!(s.local("seen"), Value::list(vec![day("2026-03-05")]));
    assert_eq!(s.local("held"), Value::list(vec![day("2026-03-05")]));
    // The day already chosen, picked again, changes nothing.
    open_date(&mut s, 0);
    press_day(&mut s, "2026-03-05");
    assert_eq!(s.local("seen"), Value::list(vec![day("2026-03-05")]));
}

fn clipboard(s: &mut Shown) -> Option<String> {
    s.cx.update(|cx| cx.read_from_clipboard().and_then(|c| c.text()))
}

/// The field is the library's text input: it is told as a text input, the editing keys work
/// inside it and the state follows each edit.
fn the_editing_keys_work_inside_a_text_field() {
    let mut s = Shown::of(view(
        "v: \"\"",
        "<TextField bind={local.v} label=\"Name\" />",
    ));
    let id = s.node("TextField", 0);
    assert!(s.read(|p, _| p.input(id).is_some()), "the library's input");
    let inputs = s.window(|w, _| w.find_all_by_role(Role::TextInput));
    assert_eq!(inputs.len(), 1);
    s.focus("TextField", 0);
    s.type_text("hello");
    s.key("backspace");
    s.key("backspace");
    assert_eq!(s.local("v"), Value::str("hel"));
    for k in ["a", "c"] {
        let k = s.secondary(k);
        s.key(&k);
    }
    assert_eq!(clipboard(&mut s).as_deref(), Some("hel"));
    s.key("end");
    let v = s.secondary("v");
    s.key(&v);
    assert_eq!(s.local("v"), Value::str("helhel"));
    let z = s.secondary("z");
    s.key(&z);
    assert_eq!(s.local("v"), Value::str("hel"));
    // Shift and an arrow select the last character; typing replaces it.
    s.key("end");
    s.key("shift-left");
    s.type_text("p");
    assert_eq!(s.local("v"), Value::str("hep"));
    assert_eq!(s.text("TextField", 0), "hep");
}

/// Between frames the field keeps its focus and its text, and a write by an action shows.
fn a_text_field_keeps_its_focus_and_text_between_frames() {
    let mut s = Shown::of(view(
        "v: \"Ada\", n: 0",
        "<TextField bind={local.v} /><Text>{local.n}</Text>",
    ));
    s.focus("TextField", 0);
    s.key("end");
    s.type_text("m");
    // Something else in the view changes, and the pane draws again.
    s.set("local.n", Value::Num(1.0));
    let (id, pane) = (s.node("TextField", 0), s.pane.clone());
    let focused =
        s.cx.update_window(s.h, move |_, window, cx| {
            let input = pane.read(cx).input(id).expect("input");
            input.read(cx).focus_handle(cx).is_focused(window)
        })
        .expect("window");
    assert!(focused, "the field keeps the focus");
    assert_eq!(s.text("TextField", 0), "Adam");
    s.set("local.v", Value::str("Bo"));
    assert_eq!(s.text("TextField", 0), "Bo");
}

fn main() {
    runner::run(
        "field_changes",
        &[
            (
                "text_field_and_area_run_on_change_once_per_changed_text",
                text_field_and_area_run_on_change_once_per_changed_text,
            ),
            (
                "a_write_by_another_control_runs_nothing",
                a_write_by_another_control_runs_nothing,
            ),
            (
                "a_choice_written_as_text_is_the_same_choice",
                a_choice_written_as_text_is_the_same_choice,
            ),
            (
                "a_number_field_runs_on_change_with_the_number",
                a_number_field_runs_on_change_with_the_number,
            ),
            (
                "a_switch_runs_on_change_with_true_or_false",
                a_switch_runs_on_change_with_true_or_false,
            ),
            (
                "a_slider_runs_on_change_once_per_changed_value",
                a_slider_runs_on_change_once_per_changed_value,
            ),
            (
                "a_select_runs_on_change_for_a_new_choice_only",
                a_select_runs_on_change_for_a_new_choice_only,
            ),
            (
                "a_segmented_control_runs_on_change_for_a_new_segment_only",
                a_segmented_control_runs_on_change_for_a_new_segment_only,
            ),
            (
                "a_date_picker_runs_on_change_with_the_day",
                a_date_picker_runs_on_change_with_the_day,
            ),
            (
                "the_editing_keys_work_inside_a_text_field",
                the_editing_keys_work_inside_a_text_field,
            ),
            (
                "a_text_field_keeps_its_focus_and_text_between_frames",
                a_text_field_keeps_its_focus_and_text_between_frames,
            ),
        ],
    );
}
