// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The rules a `Form` checks on a `CodeInput` (all of its digits) and on a `ColorPicker`
//! (required), how the length and the digits of a code are read, and what a reset puts back.

use std::rc::Rc;

use views_ir::{Doc, Limits, NodeId};
use views_runtime::{
    CODE_LENGTH, DenyAll, FORM_FIELDS, Frame, MAX_CODE_LENGTH, MemoryStore, PALETTE, PICKER_COLORS,
    Problem, Runtime, Value, code_digits, code_length, offered_colors, picked_color,
};

fn rt(src: &str) -> Runtime {
    Runtime::new(
        Doc::parse(src, &Limits::default()),
        Rc::new(DenyAll),
        MemoryStore::handle(),
        Limits::default(),
    )
}

fn node(rt: &Runtime, tag: &str, nth: usize) -> NodeId {
    let doc = rt.doc();
    doc.preorder()
        .into_iter()
        .filter(|id| doc.nodes[id].tag == tag)
        .nth(nth)
        .expect("node")
}

fn put(rt: &Runtime, field: &str, v: Value) {
    rt.set(&["local".into(), field.into()], v).expect("set");
}

fn local(rt: &Runtime, field: &str) -> Value {
    rt.get(&["local".into(), field.into()])
}

fn problem(rt: &Runtime, tag: &str, nth: usize) -> Option<Problem> {
    rt.field_problem(node(rt, tag, nth), &Frame::root())
}

#[test]
fn a_length_is_a_whole_number_of_digits_from_one_to_twelve() {
    assert_eq!(CODE_LENGTH, 6);
    assert_eq!(code_length(&Value::Null), 6);
    assert_eq!(code_length(&Value::Num(4.0)), 4);
    assert_eq!(code_length(&Value::Num(4.9)), 4);
    assert_eq!(code_length(&Value::str(" 8 ")), 8);
    assert_eq!(code_length(&Value::Num(1.0)), 1);
    assert_eq!(code_length(&Value::Num(40.0)), MAX_CODE_LENGTH);
    for none in [0.0, 0.5, -3.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(code_length(&Value::Num(none)), 6, "{none}");
    }
    assert_eq!(code_length(&Value::str("six")), 6);
    assert_eq!(code_length(&Value::Bool(true)), 6);
}

#[test]
fn the_digits_of_a_code_are_its_leading_digits() {
    assert_eq!(code_digits(&Value::str("042917"), 6), "042917");
    assert_eq!(code_digits(&Value::str(" 0429 "), 6), "0429");
    assert_eq!(code_digits(&Value::str("0429178"), 6), "042917");
    assert_eq!(code_digits(&Value::str("04-29"), 6), "04");
    assert_eq!(code_digits(&Value::str("abc"), 6), "");
    assert_eq!(code_digits(&Value::Num(1234.0), 6), "1234");
    assert_eq!(code_digits(&Value::Null, 6), "");
    // Digits of other scripts are not digits of a code.
    assert_eq!(code_digits(&Value::str("١٢٣"), 6), "");
}

const CODES: &str = r#"<View local={{ a: "", b: "123", c: "1234", d: "12a4", e: null, sent: 0, color: null, hue: "blue" }}>
<Form onSubmit={set(local.sent, local.sent + 1)}>
  <CodeInput bind={local.a} required />
  <CodeInput bind={local.b} length={4} />
  <CodeInput bind={local.c} length={4} />
  <CodeInput bind={local.d} length="4" />
  <CodeInput bind={local.e} length={1} />
  <ColorPicker bind={local.color} required />
  <ColorPicker bind={local.hue} />
</Form></View>"#;

#[test]
fn a_code_must_hold_all_of_its_digits() {
    let rt = rt(CODES);
    let code = |rt: &Runtime, nth| problem(rt, "CodeInput", nth);
    assert_eq!(code(&rt, 0), Some(Problem::Required));
    put(&rt, "a", Value::str("04291"));
    assert_eq!(code(&rt, 0), Some(Problem::Incomplete(6)));
    assert_eq!(
        code(&rt, 0).map(|p| p.text()).as_deref(),
        Some("Enter all 6 digits.")
    );
    put(&rt, "a", Value::str("042917"));
    assert_eq!(code(&rt, 0), None);
    // More digits than the length is not the code either.
    put(&rt, "a", Value::str("0429170"));
    assert_eq!(code(&rt, 0), Some(Problem::ExtraDigits(6)));
    assert_eq!(
        code(&rt, 0).map(|p| p.text()).as_deref(),
        Some("Enter only 6 digits.")
    );
    put(&rt, "a", Value::str("04a917"));
    assert_eq!(code(&rt, 0), Some(Problem::NotDigits));
    assert_eq!(
        code(&rt, 0).map(|p| p.text()).as_deref(),
        Some("Use digits only.")
    );
    // Too few digits with a letter among them: the letter is what is wrong.
    put(&rt, "a", Value::str("04-9"));
    assert_eq!(code(&rt, 0), Some(Problem::NotDigits));

    assert_eq!(code(&rt, 1), Some(Problem::Incomplete(4)));
    assert_eq!(code(&rt, 2), None);
    // A letter among the digits.
    assert_eq!(code(&rt, 3), Some(Problem::NotDigits));
    // Empty and not required: no rule broken.
    assert_eq!(code(&rt, 4), None);
    put(&rt, "e", Value::str("7"));
    assert_eq!(code(&rt, 4), None);
    put(&rt, "e", Value::Num(7.0));
    assert_eq!(code(&rt, 4), None);
    // A number is read as its digits, so a code bound to a number has no leading zeros:
    // 0429 stored as a number is 429, one digit short.
    put(&rt, "c", Value::Num(1234.0));
    assert_eq!(code(&rt, 2), None);
    put(&rt, "c", Value::Num(429.0));
    assert_eq!(code(&rt, 2), Some(Problem::Incomplete(4)));
    put(&rt, "c", Value::Num(12.5));
    assert_eq!(code(&rt, 2), Some(Problem::NotDigits));
    put(&rt, "e", Value::str("77"));
    assert_eq!(
        code(&rt, 4).map(|p| p.text()).as_deref(),
        Some("Enter only one digit.")
    );
}

#[test]
fn a_form_waits_for_a_whole_code_and_a_color() {
    let rt = rt(CODES);
    let (form, f) = (node(&rt, "Form", 0), Frame::root());
    assert!(FORM_FIELDS.contains(&"CodeInput") && FORM_FIELDS.contains(&"ColorPicker"));
    assert_eq!(problem(&rt, "ColorPicker", 0), Some(Problem::Required));
    assert_eq!(problem(&rt, "ColorPicker", 1), None);
    put(&rt, "color", Value::str(""));
    assert_eq!(problem(&rt, "ColorPicker", 0), Some(Problem::Required));

    for (field, v) in [("a", "042917"), ("b", "1234"), ("d", "1204")] {
        put(&rt, field, Value::str(v));
    }
    assert!(rt.submit(form, &f).is_empty());
    assert_eq!(local(&rt, "sent"), Value::Num(0.0));
    put(&rt, "color", Value::str("green"));
    assert_eq!(rt.submit(form, &f).len(), 1);
    assert_eq!(local(&rt, "sent"), Value::Num(1.0));

    // A reset puts back what the view declared.
    rt.reset(form, &f);
    assert_eq!(local(&rt, "a"), Value::str(""));
    assert_eq!(local(&rt, "color"), Value::Null);
    assert_eq!(local(&rt, "hue"), Value::str("blue"));
}

#[test]
fn a_list_offers_its_palette_names_once_in_order() {
    let list = Value::list(vec![
        Value::str("red"),
        Value::str("#ff0000"),
        Value::str(" blue "),
        Value::str("red"),
        Value::str("chart-2"),
    ]);
    assert_eq!(offered_colors(&list), ["red", "blue", "chart-2"]);
    assert_eq!(offered_colors(&Value::Null), PICKER_COLORS);
    assert!(offered_colors(&Value::list(vec![])).is_empty());
    for name in PICKER_COLORS {
        assert!(PALETTE.contains(name), "{name}");
    }
}

#[test]
fn a_color_picker_holds_only_an_offered_color() {
    let list = Value::list(vec![Value::str("red"), Value::str("chart-2")]);
    assert_eq!(picked_color(&Value::str(" red "), &list), Some("red"));
    assert_eq!(picked_color(&Value::str("blue"), &list), None);
    assert_eq!(
        picked_color(&Value::str("blue"), &Value::Null),
        Some("blue")
    );
    assert_eq!(picked_color(&Value::str("chart-2"), &Value::Null), None);
    for raw in ["#ff0000", "purple", "rgb(255, 0, 0)", ""] {
        assert_eq!(picked_color(&Value::str(raw), &Value::Null), None, "{raw}");
    }
    assert_eq!(picked_color(&Value::Num(1.0), &Value::Null), None);
}

const TINTS: &str = r##"<View local={{ any: "#ff0000", tint: "blue", sent: 0 }}>
<Form onSubmit={set(local.sent, local.sent + 1)}>
  <ColorPicker bind={local.any} required />
  <ColorPicker bind={local.tint} colors={["red", "chart-2"]} required />
</Form></View>"##;

#[test]
fn a_raw_color_or_a_name_not_offered_is_no_color_to_a_form() {
    let rt = rt(TINTS);
    let (form, f) = (node(&rt, "Form", 0), Frame::root());
    assert_eq!(problem(&rt, "ColorPicker", 0), Some(Problem::Required));
    put(&rt, "any", Value::str("purple"));
    assert_eq!(problem(&rt, "ColorPicker", 0), Some(Problem::Required));
    // Offered by default, but not by this picker's list.
    assert_eq!(problem(&rt, "ColorPicker", 1), Some(Problem::Required));
    assert!(rt.submit(form, &f).is_empty());
    assert_eq!(local(&rt, "sent"), Value::Num(0.0));

    put(&rt, "any", Value::str("cyan"));
    put(&rt, "tint", Value::str("chart-2"));
    assert_eq!(problem(&rt, "ColorPicker", 0), None);
    assert_eq!(problem(&rt, "ColorPicker", 1), None);
    assert_eq!(rt.submit(form, &f).len(), 1);
    assert_eq!(local(&rt, "sent"), Value::Num(1.0));
}
