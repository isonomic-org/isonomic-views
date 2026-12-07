// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The rules a `Form` checks for the author: lengths, ranges, addresses, and `required` on
//! every kind of field.

use std::rc::Rc;

use views_ir::{Doc, Limits, NodeId};
use views_runtime::{DenyAll, Frame, MemoryStore, Problem, REQUIRED_TEXT, Runtime, Value};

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

fn problem(rt: &Runtime, tag: &str) -> Option<Problem> {
    rt.field_problem(node(rt, tag, 0), &Frame::root())
}

const SRC: &str = r#"<View local={{ name: "", mail: "", bio: "", seats: 3, sent: 0 }}>
<Form onSubmit={set(local.sent, local.sent + 1)}>
  <TextField bind={local.name} required minLength={2} maxLength={5} />
  <TextField bind={local.mail} type="email" />
  <TextArea bind={local.bio} maxLength={1} />
  <NumberInput bind={local.seats} min={1} max={10} />
</Form></View>"#;

#[test]
fn text_must_fit_its_lengths_counted_in_characters() {
    let rt = rt(SRC);
    assert_eq!(problem(&rt, "TextField"), Some(Problem::Required));
    put(&rt, "name", Value::str("é"));
    assert_eq!(problem(&rt, "TextField"), Some(Problem::TooShort(2)));
    put(&rt, "name", Value::str("éàü"));
    assert_eq!(problem(&rt, "TextField"), None);
    put(&rt, "name", Value::str("éàüöñç"));
    assert_eq!(problem(&rt, "TextField"), Some(Problem::TooLong(5)));

    // An empty field that is not required breaks no rule.
    assert_eq!(problem(&rt, "TextArea"), None);
    put(&rt, "bio", Value::str("ab"));
    assert_eq!(problem(&rt, "TextArea"), Some(Problem::TooLong(1)));
}

#[test]
fn an_email_field_wants_an_address_and_a_number_its_range() {
    let rt = rt(SRC);
    let mail = node(&rt, "TextField", 1);
    let f = Frame::root();
    assert_eq!(rt.field_problem(mail, &f), None);
    put(&rt, "mail", Value::str("ada"));
    assert_eq!(rt.field_problem(mail, &f), Some(Problem::NotEmail));
    put(&rt, "mail", Value::str(" ada@example.com "));
    assert_eq!(rt.field_problem(mail, &f), None);

    assert_eq!(problem(&rt, "NumberInput"), None);
    put(&rt, "seats", Value::Num(0.0));
    assert_eq!(problem(&rt, "NumberInput"), Some(Problem::Below(1.0)));
    put(&rt, "seats", Value::Num(10.5));
    assert_eq!(problem(&rt, "NumberInput"), Some(Problem::Above(10.0)));
    put(&rt, "seats", Value::Num(10.0));
    assert_eq!(problem(&rt, "NumberInput"), None);
}

#[test]
fn a_broken_rule_stops_the_submit_like_an_empty_required_field() {
    let rt = rt(SRC);
    let (form, f) = (node(&rt, "Form", 0), Frame::root());
    put(&rt, "name", Value::str("Ada"));
    put(&rt, "mail", Value::str("ada"));
    assert_eq!(rt.form_problems(form, &f), [node(&rt, "TextField", 1)]);
    assert!(rt.submit(form, &f).is_empty());
    assert!(rt.form_stopped(form, &f));
    put(&rt, "mail", Value::str("ada@example.com"));
    assert_eq!(rt.submit(form, &f).len(), 1);
    assert!(!rt.form_stopped(form, &f));
}

#[test]
fn every_rule_has_its_own_line() {
    for (p, text) in [
        (Problem::Required, REQUIRED_TEXT),
        (Problem::TooShort(1), "Use at least 1 character."),
        (Problem::TooShort(8), "Use at least 8 characters."),
        (Problem::TooLong(140), "Use at most 140 characters."),
        (Problem::Below(0.5), "Enter 0.5 or more."),
        (Problem::Above(10.0), "Enter 10 or less."),
        (Problem::NotEmail, "Enter an email address."),
    ] {
        assert_eq!(p.text(), text);
    }
}

#[test]
fn required_reads_each_kind_of_field_in_its_own_way() {
    let src = r#"<View local={{ ok: false, on: false, stars: 0, plan: null, size: null, day: null, level: 0 }}>
<Form>
  <Checkbox bind={local.ok} label="I agree" required />
  <Switch bind={local.on} label="Alerts" required />
  <Rating bind={local.stars} required />
  <RadioGroup bind={local.plan} options={["a", "b"]} required />
  <SegmentedControl bind={local.size} options={["s", "m"]} required />
  <DatePicker bind={local.day} required />
  <Slider bind={local.level} />
</Form></View>"#;
    let rt = rt(src);
    let (form, f) = (node(&rt, "Form", 0), Frame::root());
    let fields = rt.form_fields(form, &f);
    assert_eq!(fields.len(), 7);
    // All but the slider, which holds a number and has no rule.
    assert_eq!(rt.form_problems(form, &f).len(), 6);
    for (name, v) in [
        ("ok", Value::Bool(true)),
        ("on", Value::Bool(true)),
        ("stars", Value::Num(1.0)),
        ("plan", Value::str("a")),
        ("size", Value::str("m")),
        ("day", Value::str("2026-12-06")),
    ] {
        put(&rt, name, v);
    }
    assert!(rt.form_problems(form, &f).is_empty());

    // A reset puts every kind back.
    put(&rt, "level", Value::Num(40.0));
    rt.reset(form, &f);
    assert_eq!(rt.form_problems(form, &f).len(), 6);
    assert_eq!(rt.get(&["local".into(), "level".into()]), Value::Num(0.0));
}

#[test]
fn limits_that_are_no_numbers_and_disabled_fields_are_ignored() {
    let src = r#"<View local={{ a: "abc", b: "", n: 5, x: "abc" }}>
<Form>
  <TextField bind={local.a} minLength="many" maxLength={-1} />
  <TextField bind={local.b} required disabled />
  <NumberInput bind={local.n} min="NaN" max={1 / 0} />
  <TextField bind={local.x} maxLength="2" />
</Form></View>"#;
    let rt = rt(src);
    let (form, f) = (node(&rt, "Form", 0), Frame::root());
    assert_eq!(rt.form_problems(form, &f), [node(&rt, "TextField", 2)]);
}

#[test]
fn fields_under_else_are_checked_only_while_their_branch_shows() {
    let src = r#"<View local={{ team: false, name: "", org: "" }}>
<Form>
  <If when={local.team}><TextField bind={local.org} required /></If>
  <Else><TextField bind={local.name} required /></Else>
</Form></View>"#;
    let rt = rt(src);
    let (form, f) = (node(&rt, "Form", 0), Frame::root());
    assert_eq!(rt.form_problems(form, &f), [node(&rt, "TextField", 1)]);
    put(&rt, "team", Value::Bool(true));
    assert_eq!(rt.form_problems(form, &f), [node(&rt, "TextField", 0)]);
}
