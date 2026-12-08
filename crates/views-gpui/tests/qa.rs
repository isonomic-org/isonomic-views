// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Headless tests of what a reader meets: Tab, Shift-Tab, Space and Enter on fields, a
//! checkbox and a button; each control's accessible name; a placeholder after an edit or
//! while streaming; and an accordion's open section after streaming.
//!
//! The UI platform must be created on the main thread, so this file has its own `main`.
//! Cases that show an open issue run only with `--ignored`; each names its issue.

mod layout_support;
mod qa_support;

use layout_support::Shown;
use qa_support::{Case, corpus, shown_all, with_fixtures};
use ui::{Focusable, test::TestQueryExt};
use views_expr::Value;
use views_ir::NodeId;

const FORM: &str = r#"<View version="0.1" local={{ a: "", b: "", ok: false, presses: 0 }}>
  <Col class="gap-2">
    <TextField bind={local.a} label="First" />
    <TextField bind={local.b} label="Second" />
    <Checkbox bind={local.ok} label="Agree" />
    <Button onClick={set(local.presses, local.presses + 1)}>Send</Button>
  </Col>
</View>"#;

/// Which of the fields has the focus: its index, or none.
fn focused_field(s: &mut Shown, fields: &[NodeId]) -> Option<usize> {
    let pane = s.pane.clone();
    let fields = fields.to_vec();
    s.cx.update_window(s.h, move |_, window, cx| {
        let p = pane.read(cx);
        fields.iter().position(|id| {
            p.input(*id)
                .is_some_and(|i| i.read(cx).focus_handle(cx).is_focused(window))
        })
    })
    .expect("window")
}

/// Put the focus in a field, as a click in it does.
fn focus_field(s: &mut Shown, id: NodeId) {
    let pane = s.pane.clone();
    s.window(move |window, cx| {
        let input = pane.read(cx).input(id).expect("input");
        input.update(cx, |st, cx| st.focus(window, cx));
    });
}

fn tab_moves_through_the_fields_in_order() {
    let mut s = qa_support::open(FORM, 720., 600.);
    let fields = [s.node("TextField", 0), s.node("TextField", 1)];
    focus_field(&mut s, fields[0]);
    assert_eq!(focused_field(&mut s, &fields), Some(0));
    s.press("tab");
    assert_eq!(
        focused_field(&mut s, &fields),
        Some(1),
        "tab goes to the next field"
    );
    s.press("shift-tab");
    assert_eq!(
        focused_field(&mut s, &fields),
        Some(0),
        "shift-tab goes back"
    );
}

fn a_focused_checkbox_and_button_answer_the_keyboard() {
    let mut s = qa_support::open(FORM, 720., 600.);
    let fields = [s.node("TextField", 0), s.node("TextField", 1)];
    focus_field(&mut s, fields[1]);
    // Past the second field: the checkbox, then the button.
    s.press("tab");
    s.press("space");
    let ok = s.get(&["local", "ok"]);
    s.press("tab");
    s.press("enter");
    s.press("space");
    let presses = s.get(&["local", "presses"]);
    eprintln!("checkbox after space: {ok:?}; button presses after enter and space: {presses:?}");
    assert_eq!(ok, Value::Bool(true), "space toggles the focused checkbox");
    assert_eq!(
        presses,
        Value::Num(2.0),
        "enter and space press the focused button"
    );
}

const FAQ: &str = r#"<View version="0.1">
  <Accordion>
    <Section title="One"><Text>first body</Text></Section>
    <Section title="Two" open><Text>second body</Text></Section>
  </Accordion>
</View>"#;

/// A section marked `open` is open whether the view arrives whole or streamed.
fn a_section_marked_open_is_open_after_streaming() {
    let mut whole = qa_support::open(FAQ, 720., 600.);
    let expected = shown_all(&mut whole);
    assert!(
        expected.iter().any(|(_, t)| t == "second body"),
        "{expected:?}"
    );
    let mut s = qa_support::open("", 720., 600.);
    for line in FAQ.split_inclusive('\n') {
        s.append(line);
    }
    assert_eq!(shown_all(&mut s), expected);
}

const FIELD: &str = r#"<View version="0.1" local={{ q: "" }}><TextField bind={local.q} placeholder="Search orders" /></View>"#;

fn placeholder(s: &mut Shown) -> String {
    let id = s.node("TextField", 0);
    let pane = s.pane.clone();
    s.cx.update(|cx| {
        let p = pane.read(cx);
        p.input(id)
            .expect("input")
            .read(cx)
            .presentation()
            .placeholder()
            .to_string()
    })
}

/// An edit to a field's placeholder shows, as an edit to any other prop does.
fn an_edited_placeholder_shows() {
    let mut s = qa_support::open(FIELD, 720., 600.);
    assert_eq!(placeholder(&mut s), "Search orders");
    s.edit("Search orders", "Find a customer");
    assert_eq!(placeholder(&mut s), "Find a customer");
}

/// A placeholder that arrives in pieces shows whole.
fn a_streamed_placeholder_shows_whole() {
    let mut s = qa_support::open("", 720., 600.);
    let cut = FIELD.find("orders").expect("cut");
    s.append(&FIELD[..cut]);
    s.append(&FIELD[cut..]);
    assert_eq!(placeholder(&mut s), "Search orders");
}

/// Every control a reader can operate has an accessible name.
fn controls_carry_their_labels_for_assistive_technology() {
    let mut s = qa_support::open(FORM, 720., 600.);
    let missing: Vec<&str> = ["First", "Second", "Agree", "Send"]
        .into_iter()
        .filter(|label| {
            s.cx.update_window(s.h, |_, window, _| {
                window.find_all_by_label(label).is_empty()
            })
            .expect("window")
        })
        .collect();
    assert!(missing.is_empty(), "nothing is labelled {missing:?}");
}

const LABELLED: &str = r#"<View version="0.1" local={{ t: "", n: 1, on: false, s: "a", d: "2026-03-04", h: "09:30", m: "2026-03", tags: [], c: "blue", code: "", r: 2, p: "a" }}>
  <Col class="gap-2">
    <TextField bind={local.t} label="Name of TextField" />
    <TextArea bind={local.t} label="Name of TextArea" />
    <NumberInput bind={local.n} label="Name of NumberInput" />
    <Checkbox bind={local.on} label="Name of Checkbox" />
    <Switch bind={local.on} label="Name of Switch" />
    <Slider bind={local.n} label="Name of Slider" />
    <Select bind={local.s} options={["a", "b"]} label="Name of Select" />
    <Combobox bind={local.s} options={["a", "b"]} label="Name of Combobox" />
    <SegmentedControl bind={local.p} options={["a", "b"]} label="Name of SegmentedControl" />
    <RadioGroup bind={local.p} options={["a", "b"]} label="Name of RadioGroup" />
    <Rating bind={local.r} label="Name of Rating" />
    <DatePicker bind={local.d} label="Name of DatePicker" />
    <TimePicker bind={local.h} label="Name of TimePicker" />
    <MonthPicker bind={local.m} label="Name of MonthPicker" />
    <TagInput bind={local.tags} label="Name of TagInput" />
    <ColorPicker bind={local.c} label="Name of ColorPicker" />
    <CodeInput bind={local.code} label="Name of CodeInput" />
  </Col>
</View>"#;

/// Every form control's `label` is its accessible name.
fn every_labelled_control_has_its_label_as_its_accessible_name() {
    let mut s = qa_support::open(LABELLED, 720., 1600.);
    let tags = [
        "TextField",
        "TextArea",
        "NumberInput",
        "Checkbox",
        "Switch",
        "Slider",
        "Select",
        "Combobox",
        "SegmentedControl",
        "RadioGroup",
        "Rating",
        "DatePicker",
        "TimePicker",
        "MonthPicker",
        "TagInput",
        "ColorPicker",
        "CodeInput",
    ];
    let missing: Vec<&str> = tags
        .into_iter()
        .filter(|tag| {
            let label = format!("Name of {tag}");
            s.cx.update_window(s.h, |_, window, _| {
                window.find_all_by_label(&label).is_empty()
            })
            .expect("window")
        })
        .collect();
    assert!(missing.is_empty(), "no accessible name on {missing:?}");
}

fn faq_streams_like_it_reads_whole() {
    let src = corpus()
        .into_iter()
        .find(|(n, _)| n == "faq")
        .expect("faq")
        .1;
    let mut s = with_fixtures("", 720., 900.);
    for piece in src.split_inclusive('>') {
        s.append(piece);
    }
    let mut whole = with_fixtures(&src, 720., 900.);
    assert_eq!(shown_all(&mut s), shown_all(&mut whole));
}

const CASES: &[Case] = &[
    (
        "tab_moves_through_the_fields_in_order",
        tab_moves_through_the_fields_in_order,
    ),
    (
        "a_focused_checkbox_and_button_answer_the_keyboard",
        a_focused_checkbox_and_button_answer_the_keyboard,
    ),
];

/// Cases that show an open issue, with its link: run with `--ignored`.
const IGNORED: &[(&str, &str, fn())] = &[
    (
        "a_section_marked_open_is_open_after_streaming",
        "https://github.com/isonomic-org/isonomic-views/issues/125",
        a_section_marked_open_is_open_after_streaming,
    ),
    (
        "an_edited_placeholder_shows",
        "https://github.com/isonomic-org/isonomic-views/issues/126",
        an_edited_placeholder_shows,
    ),
    (
        "a_streamed_placeholder_shows_whole",
        "https://github.com/isonomic-org/isonomic-views/issues/126",
        a_streamed_placeholder_shows_whole,
    ),
    (
        "controls_carry_their_labels_for_assistive_technology",
        "https://github.com/isonomic-org/isonomic-views/issues/127",
        controls_carry_their_labels_for_assistive_technology,
    ),
    (
        "every_labelled_control_has_its_label_as_its_accessible_name",
        "https://github.com/isonomic-org/isonomic-views/issues/127",
        every_labelled_control_has_its_label_as_its_accessible_name,
    ),
    (
        "faq_streams_like_it_reads_whole",
        "https://github.com/isonomic-org/isonomic-views/issues/125",
        faq_streams_like_it_reads_whole,
    ),
];

fn main() {
    qa_support::run("qa", CASES, IGNORED);
}
