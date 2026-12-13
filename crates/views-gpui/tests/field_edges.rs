// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Form controls at their edges in a hidden window: editing keys inside a text field, a
//! field with no `bind`, pasted text, a number with group separators, a select that follows
//! its state, a slider's page keys and track, and a checkbox drawn partly checked.
//!
//! The UI platform must be created on the main thread, so this file has its own `main`.

mod field_support;
mod runner;

use field_support::*;
use ui::Role;
use views_ir::Limits;

fn view(local: &str, body: &str) -> String {
    format!("<View version=\"0.1\" local={{{{ {local} }}}}>{body}</View>")
}

fn clipboard(s: &mut Shown) -> Option<String> {
    s.cx.update(|cx| cx.read_from_clipboard().and_then(|c| c.text()))
}

fn copy(s: &mut Shown, text: &str) {
    let text = text.to_string();
    s.cx.update(|cx| cx.write_to_clipboard(ui::ClipboardItem::new_string(text)));
}

/// The platform's key for `what`: macOS first, then the others.
fn platform(s: &mut Shown, mac: &str, other: &str) -> String {
    if s.is_mac() { mac } else { other }.to_string()
}

fn shift_arrows_cut_undo_and_redo_edit_a_field() {
    let mut s = Shown::of(view("s: \"one two three\"", "<TextField bind={local.s} />"));
    s.focus("TextField", 0);
    s.key("end");
    for _ in 0..5 {
        s.key("shift-left");
    }
    let cut = s.secondary("x");
    s.key(&cut);
    assert_eq!(s.local("s"), Value::str("one two "));
    assert_eq!(clipboard(&mut s).as_deref(), Some("three"));
    let undo = s.secondary("z");
    s.key(&undo);
    assert_eq!(s.local("s"), Value::str("one two three"));
    let redo = platform(&mut s, "cmd-shift-z", "ctrl-y");
    s.key(&redo);
    assert_eq!(s.local("s"), Value::str("one two "));
}

fn word_and_line_keys_move_the_caret() {
    let mut s = Shown::of(view("s: \"one two three\"", "<TextField bind={local.s} />"));
    s.focus("TextField", 0);
    s.key("end");
    let word = platform(&mut s, "alt-left", "ctrl-left");
    s.key(&word);
    s.type_text("big ");
    assert_eq!(s.local("s"), Value::str("one two big three"));
    let start = platform(&mut s, "cmd-left", "home");
    s.key(&start);
    s.type_text(">");
    assert_eq!(s.local("s"), Value::str(">one two big three"));
    // A selection is replaced by what is typed.
    let all = s.secondary("a");
    s.key(&all);
    s.type_text("x");
    assert_eq!(s.local("s"), Value::str("x"));
}

fn a_masked_field_gives_nothing_to_copy_or_cut() {
    let mut s = Shown::of(view(
        "p: \"secret\"",
        "<TextField bind={local.p} type=\"password\" />",
    ));
    copy(&mut s, "before");
    s.focus("TextField", 0);
    for k in ["a", "c", "x"] {
        let k = s.secondary(k);
        s.key(&k);
    }
    assert_eq!(clipboard(&mut s).as_deref(), Some("before"));
    assert_eq!(s.local("p"), Value::str("secret"));
}

fn line_breaks_pasted_into_one_line_are_not_stored() {
    let mut s = Shown::of(view("s: \"\"", "<TextField bind={local.s} />"));
    copy(&mut s, "one\ntwo\r\nthree");
    s.focus("TextField", 0);
    let v = s.secondary("v");
    s.key(&v);
    let got = s.local("s").to_text();
    assert!(got.contains("one") && got.contains("three"), "{got:?}");
    assert!(!got.contains('\n') && !got.contains('\r'), "{got:?}");
}

fn a_paste_over_the_text_limit_is_cut_and_reported() {
    let mut s = Shown::of(view("s: \"\"", "<TextField bind={local.s} />"));
    copy(&mut s, &"a".repeat(1024 * 1024));
    s.focus("TextField", 0);
    let v = s.secondary("v");
    s.key(&v);
    let limit = Limits::default().max_text;
    assert!(s.local("s").to_text().len() <= limit);
    assert!(s.text("TextField", 0).len() <= limit);
    assert!(!s.codes().is_empty(), "the cut is reported");
}

fn a_field_without_a_bind_keeps_what_is_typed() {
    let mut s = Shown::of(view(
        "n: 0",
        "<TextField label=\"Loose\" onChange={set(local.n, local.n + 1)} />",
    ));
    s.focus("TextField", 0);
    s.type_text("abc");
    assert_eq!(s.text("TextField", 0), "abc");
    assert_eq!(s.local("n"), Value::Num(3.0));
}

fn a_number_with_group_separators_is_read_without_them() {
    let mut s = Shown::of(view("n: null", "<NumberInput bind={local.n} />"));
    for (text, want) in [("1,000", 1000.0), ("-12,345.5", -12345.5), (".5", 0.5)] {
        s.write("NumberInput", 0, text);
        assert_eq!(s.local("n").as_num(), Some(want), "{text:?}");
    }
    // Text that cannot become a number is not taken.
    for text in ["1e3", " 7 ", "1.2.3", "\u{661}\u{662}"] {
        s.write("NumberInput", 0, text);
        assert_eq!(s.local("n").as_num(), Some(0.5), "{text:?}");
    }
}

fn combo(s: &mut Shown, nth: usize) -> ElementSnapshot {
    s.window(move |w, _| w.find_all_by_role(Role::ComboBox)[nth].clone())
}

fn press_combo(s: &mut Shown, nth: usize) {
    let eid = combo(s, nth).path().last().cloned().expect("id");
    s.window(move |w, cx| w.click(eid, cx));
}

fn the_arrow_keys_move_from_the_chosen_option() {
    let mut s = Shown::of(view(
        "v: \"b\"",
        "<Select bind={local.v} options={[\"a\", \"b\", \"c\"]} />",
    ));
    press_combo(&mut s, 0);
    s.key("down");
    s.key("enter");
    assert_eq!(s.local("v"), Value::str("c"));
    press_combo(&mut s, 0);
    s.key("up");
    s.key("up");
    s.key("enter");
    assert_eq!(s.local("v"), Value::str("a"));
}

fn a_select_follows_a_value_that_is_no_option() {
    let mut s = Shown::of(view(
        "v: \"zzz\", w: \"a\"",
        "<Select bind={local.v} options={[\"a\", \"b\"]} placeholder=\"Pick\" />\
         <Select bind={local.w} options={[\"a\", \"b\"]} placeholder=\"Pick\" />",
    ));
    assert_eq!(s.shown("Select", 0), "");
    assert_eq!(s.local("v"), Value::str("zzz"));
    assert_eq!(combo(&mut s, 1).value(), Some("a"));
    s.set("local.w", Value::Null);
    assert_eq!(s.shown("Select", 1), "");
    assert_ne!(combo(&mut s, 1).value(), Some("a"));
    s.set("local.w", Value::str("b"));
    assert_eq!(combo(&mut s, 1).value(), Some("b"));
}

fn page_keys_and_a_press_on_the_track_move_a_slider() {
    let mut s = Shown::of(view(
        "n: 50",
        "<Slider bind={local.n} step={5} label=\"Seats\" />",
    ));
    s.tab();
    for (key, want) in [
        ("pageup", 100.0),
        ("pagedown", 50.0),
        ("home", 0.0),
        ("end", 100.0),
    ] {
        s.key(key);
        assert_eq!(s.local("n"), Value::Num(want), "{key}");
    }
    // A press near the start of the track takes the value there, on the step grid.
    let b = s.window(|w, _| w.find_all("slider-bar-container")[0].bounds());
    let at = ui::point(
        b.origin.x + b.size.width * 0.2,
        b.origin.y + b.size.height / 2.0,
    );
    s.down(at);
    s.up(at);
    let n = s.local("n").as_num().expect("a number");
    assert!(n < 50.0 && n % 5.0 == 0.0, "{n}");
}

fn a_checkbox_drawn_partly_checked() {
    let mut s = Shown::of(view(
        "on: false, some: true, ok: false",
        "<Form onSubmit={set(local.ok, true)}>\
           <Checkbox bind={local.on} indeterminate={local.some} label=\"All\" required />\
           <Button type=\"submit\">Go</Button>\
         </Form>",
    ));
    assert_eq!(s.codes(), Vec::<String>::new());
    let c = s.snap("Checkbox", 0);
    assert_eq!(c.indeterminate(), Some(true));
    // A required box drawn partly checked counts as off, even when its state is true.
    s.set("local.on", Value::Bool(true));
    s.press_button(0);
    assert_eq!(s.local("ok"), Value::Bool(false));
    // A press on a partly checked box stores true.
    s.set("local.on", Value::Bool(false));
    s.press("Checkbox", 0);
    assert_eq!(s.local("on"), Value::Bool(true));
    s.set("local.some", Value::Bool(false));
    assert_eq!(s.snap("Checkbox", 0).indeterminate(), Some(false));
    assert_eq!(s.snap("Checkbox", 0).checked(), Some(true));
    s.press_button(0);
    assert_eq!(s.local("ok"), Value::Bool(true));
}

fn backspace_in_an_empty_tag_field_takes_the_last_tag() {
    let mut s = Shown::of(view("t: [\"a\", \"b\"]", "<TagInput bind={local.t} />"));
    s.focus("TagInput", 0);
    s.type_text("c");
    // Backspace first deletes what is typed, then takes tags out one by one.
    s.key("backspace");
    assert_eq!(s.local("t"), list(&["a", "b"]));
    s.key("backspace");
    assert_eq!(s.local("t"), list(&["a"]));
    s.key("backspace");
    s.key("backspace");
    assert_eq!(s.local("t"), list(&[]));
}

fn main() {
    runner::run(
        "field_edges",
        &[
            (
                "shift_arrows_cut_undo_and_redo_edit_a_field",
                shift_arrows_cut_undo_and_redo_edit_a_field,
            ),
            (
                "word_and_line_keys_move_the_caret",
                word_and_line_keys_move_the_caret,
            ),
            (
                "a_masked_field_gives_nothing_to_copy_or_cut",
                a_masked_field_gives_nothing_to_copy_or_cut,
            ),
            (
                "line_breaks_pasted_into_one_line_are_not_stored",
                line_breaks_pasted_into_one_line_are_not_stored,
            ),
            (
                "a_paste_over_the_text_limit_is_cut_and_reported",
                a_paste_over_the_text_limit_is_cut_and_reported,
            ),
            (
                "a_field_without_a_bind_keeps_what_is_typed",
                a_field_without_a_bind_keeps_what_is_typed,
            ),
            (
                "a_number_with_group_separators_is_read_without_them",
                a_number_with_group_separators_is_read_without_them,
            ),
            (
                "the_arrow_keys_move_from_the_chosen_option",
                the_arrow_keys_move_from_the_chosen_option,
            ),
            (
                "a_select_follows_a_value_that_is_no_option",
                a_select_follows_a_value_that_is_no_option,
            ),
            (
                "page_keys_and_a_press_on_the_track_move_a_slider",
                page_keys_and_a_press_on_the_track_move_a_slider,
            ),
            (
                "backspace_in_an_empty_tag_field_takes_the_last_tag",
                backspace_in_an_empty_tag_field_takes_the_last_tag,
            ),
            (
                "a_checkbox_drawn_partly_checked",
                a_checkbox_drawn_partly_checked,
            ),
        ],
    );
}
