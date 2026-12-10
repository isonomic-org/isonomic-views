// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The invalid look of a field with an error (the danger ring) on the controls that take an
//! `error`; the text limit on what a field holds and stores, typed, pasted or set by an
//! action; and a segmented control whose value is none of its options.
//!
//! The UI platform must be created on the main thread, so this file has its own `main`.

mod field_support;
mod runner;

use field_support::*;
use ui::ClipboardItem;

fn view(local: &str, body: &str) -> String {
    format!("<View version=\"0.1\" local={{{{ {local} }}}}>{body}</View>")
}

/// Whether the last frame drew the `nth` `tag` control with the invalid look.
fn ringed(s: &mut Shown, tag: &str, nth: usize) -> bool {
    let id = s.node(tag, nth);
    s.read(|p, _| p.ringed(id))
}

/// The pane in `s` draws its popups inside itself (`true`) or over the window.
fn contain(s: &mut Shown, contained: bool) {
    s.update(|p, cx| p.set_contained(contained, cx));
}

/// One of each control with an error from `local.bad`.
const CONTROLS: &[(&str, &str)] = &[
    ("TextField", "bind={local.t}"),
    ("NumberInput", "bind={local.n}"),
    ("Select", r#"bind={local.s} options={["a", "b"]}"#),
    (
        "Select",
        r#"bind={local.many} multiple options={["a", "b"]}"#,
    ),
    ("Combobox", r#"bind={local.s} options={["a", "b"]}"#),
    ("DatePicker", "bind={local.d}"),
    ("DatePicker", "bind={local.r} range"),
    ("DatePicker", "bind={local.at} time"),
    ("TimePicker", "bind={local.h}"),
];

fn every_control(error: &str) -> String {
    let body: String = CONTROLS
        .iter()
        .map(|(tag, attrs)| format!("<{tag} {attrs} error={{{error}}} />"))
        .collect();
    view(
        r#"t: "", n: 1, s: "a", many: [], d: "2026-03-04", r: null, at: null, h: "09:30", bad: true"#,
        &body,
    )
}

/// The `nth` of `tag` among `CONTROLS`, for the message.
fn nth_of(i: usize) -> (&'static str, usize) {
    let tag = CONTROLS[i].0;
    let nth = CONTROLS[..i].iter().filter(|(t, _)| *t == tag).count();
    (tag, nth)
}

fn rings_follow_the_error(contained: bool) {
    let mut s = Shown::of(every_control(r#"local.bad ? "Wrong." : null"#));
    contain(&mut s, contained);
    for (i, (_, attrs)) in CONTROLS.iter().enumerate() {
        let (tag, nth) = nth_of(i);
        assert!(
            ringed(&mut s, tag, nth),
            "{tag} {attrs} (contained {contained}) has no ring"
        );
        assert_eq!(s.error(tag, nth).as_deref(), Some("Wrong."));
    }
    // The ring goes with the error.
    s.set("local.bad", Value::Bool(false));
    for i in 0..CONTROLS.len() {
        let (tag, nth) = nth_of(i);
        assert!(!ringed(&mut s, tag, nth), "{tag} keeps its ring");
    }
}

/// Given a text field, a number field, selects, a combobox, date pickers (one day, a range,
/// a day and time) and a time picker, each with an error, when they are drawn, then each has
/// the danger ring; when the error goes, so does every ring.
fn an_error_rings_every_field() {
    rings_follow_the_error(false);
}

/// As above, in a pane that draws its popups inside itself: a select and a date picker are
/// then opener buttons, and the ring goes around the button.
fn an_error_rings_every_contained_field() {
    rings_follow_the_error(true);
}

/// Given fields whose error is blank (null, "" or spaces), when they are drawn, then none
/// has the ring.
fn a_blank_error_rings_nothing() {
    for blank in ["null", r#""""#, r#""   ""#] {
        let mut s = Shown::of(every_control(blank));
        for i in 0..CONTROLS.len() {
            let (tag, nth) = nth_of(i);
            assert!(!ringed(&mut s, tag, nth), "{tag} rings for {blank}");
        }
    }
}

/// Given a required number field, select and date picker in a form, when the form is
/// submitted empty, then each says it is required and has the ring.
fn a_form_rule_rings_the_field() {
    let mut s = Shown::of(view(
        "n: null, s: null, d: null",
        r#"<Form><NumberInput bind={local.n} required /><Select bind={local.s} options={["a"]} required /><DatePicker bind={local.d} required /><Button type="submit">Go</Button></Form>"#,
    ));
    for tag in ["NumberInput", "Select", "DatePicker"] {
        assert!(!ringed(&mut s, tag, 0), "{tag} rings before a submit");
    }
    s.press_button(0);
    for tag in ["NumberInput", "Select", "DatePicker"] {
        assert!(s.error(tag, 0).is_some(), "{tag} says nothing");
        assert!(ringed(&mut s, tag, 0), "{tag} has no ring");
    }
}

const LIMIT: usize = 16 * 1024;

fn limited(body: &str) -> Shown {
    Shown::of(view(
        r#"s: "", a: "", big: """#,
        &format!("{body}<Button onClick={{set(local.s, local.big)}}>Copy</Button>"),
    ))
}

/// Given a text field and a text area, when the reader pastes a megabyte into each, then
/// each stores and holds the first 16 KB, and the cut is reported as `limit-text`.
fn a_paste_past_the_limit_is_cut() {
    let mut s = limited("<TextField bind={local.s} /><TextArea bind={local.a} />");
    let big = "a".repeat(1024 * 1024);
    s.cx.update(|cx| cx.write_to_clipboard(ClipboardItem::new_string(big)));
    let paste = s.secondary("v");
    for (tag, field) in [("TextField", "s"), ("TextArea", "a")] {
        s.focus(tag, 0);
        s.key(&paste);
        assert_eq!(s.local(field).to_text().len(), LIMIT, "{tag} stores");
        assert_eq!(s.text(tag, 0).len(), LIMIT, "{tag} holds");
    }
    assert!(
        s.codes().iter().any(|c| c == "limit-text"),
        "{:?}",
        s.codes()
    );
}

/// Given a text field holding exactly the limit, when the reader types one more letter,
/// then the field still stores and holds the limit; at the limit nothing is reported.
fn typing_at_the_limit_adds_nothing() {
    let mut s = limited("<TextField bind={local.s} />");
    s.write("TextField", 0, &"b".repeat(LIMIT));
    assert_eq!(s.local("s").to_text().len(), LIMIT);
    assert!(!s.codes().iter().any(|c| c == "limit-text"));
    s.focus("TextField", 0);
    s.key("end");
    s.type_text("c");
    assert_eq!(s.local("s").to_text().len(), LIMIT);
    assert_eq!(s.text("TextField", 0).len(), LIMIT);
    assert!(!s.text("TextField", 0).contains('c'));
}

/// Given state that holds a text past the limit (put there from outside the view), when an
/// action copies it into a field's state, then the state and the field hold the first
/// 16 KB, and the cut is reported. A field drawing longer state shows only the limit.
fn an_action_past_the_limit_is_cut() {
    let mut s = limited("<TextField bind={local.s} /><TextField bind={local.big} />");
    s.set("local.big", Value::str("d".repeat(LIMIT * 2)));
    assert_eq!(
        s.text("TextField", 1).len(),
        LIMIT,
        "a field shows the limit"
    );
    s.press_button(0);
    assert_eq!(s.local("s").to_text().len(), LIMIT);
    assert_eq!(s.text("TextField", 0).len(), LIMIT);
    assert!(
        s.codes().iter().any(|c| c == "limit-text"),
        "{:?}",
        s.codes()
    );
}

/// Given a required segmented control in a form, bound to null and then to a value that is
/// none of its options, when it is drawn, then no segment is chosen; a submit says it is
/// required; the first press chooses.
fn a_segmented_control_on_no_option_chooses_none() {
    let mut s = Shown::of(view(
        "v: null",
        r#"<Form><SegmentedControl bind={local.v} options={["a", "b"]} required /><Button type="submit">Go</Button></Form>"#,
    ));
    let none_chosen = |s: &mut Shown| {
        for part in 0..2usize {
            let seg = s.snap_part("SegmentedControl", 0, part);
            assert_ne!(seg.selected(), Some(true), "segment {part} is chosen");
        }
    };
    none_chosen(&mut s);
    s.press_button(0);
    assert_eq!(
        s.error("SegmentedControl", 0).as_deref(),
        Some("This field is required.")
    );
    none_chosen(&mut s);
    s.set("local.v", Value::str("z"));
    none_chosen(&mut s);
    s.press_part("SegmentedControl", 0, 0usize);
    assert_eq!(s.local("v"), Value::str("a"));
    assert_eq!(
        s.snap_part("SegmentedControl", 0, 0usize).selected(),
        Some(true)
    );
    assert_ne!(
        s.snap_part("SegmentedControl", 0, 1usize).selected(),
        Some(true)
    );
}

fn main() {
    runner::run(
        "field_rings",
        &[
            ("an_error_rings_every_field", an_error_rings_every_field),
            (
                "an_error_rings_every_contained_field",
                an_error_rings_every_contained_field,
            ),
            ("a_blank_error_rings_nothing", a_blank_error_rings_nothing),
            ("a_form_rule_rings_the_field", a_form_rule_rings_the_field),
            (
                "a_paste_past_the_limit_is_cut",
                a_paste_past_the_limit_is_cut,
            ),
            (
                "typing_at_the_limit_adds_nothing",
                typing_at_the_limit_adds_nothing,
            ),
            (
                "an_action_past_the_limit_is_cut",
                an_action_past_the_limit_is_cut,
            ),
            (
                "a_segmented_control_on_no_option_chooses_none",
                a_segmented_control_on_no_option_chooses_none,
            ),
        ],
    );
}
