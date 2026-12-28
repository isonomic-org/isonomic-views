// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Disabled groups and read-only controls: a `Field` or `Form` that is disabled disables the
//! controls inside it, which then neither stop nor feed a submit; a read-only control takes
//! no write through its bind and runs no `onChange`; a checkbox group must have one ticked
//! when it is required. A disabled group reaches no further than a dialog inside it, and a
//! list in it is not reordered; a disabled form neither submits nor resets.

use std::rc::Rc;

use views_ir::{Doc, Limits, NodeId};
use views_runtime::{FixtureHost, Frame, MemoryStore, Runtime, Value};

fn rt(src: &str) -> Runtime {
    Runtime::new(
        Doc::parse(src, &Limits::default()),
        Rc::new(FixtureHost::default()),
        MemoryStore::handle(),
        Limits::default(),
    )
}

fn node(rt: &Runtime, tag: &str, nth: usize) -> NodeId {
    (rt.doc().preorder().into_iter())
        .filter(|id| rt.doc().nodes[id].tag == tag)
        .nth(nth)
        .unwrap()
}

fn local(rt: &Runtime, field: &str) -> Value {
    rt.get(&["local".into(), field.into()])
}

#[test]
fn a_disabled_field_disables_what_it_holds() {
    let rt = rt(r#"<View local={{ off: true, a: "", b: "" }}>
  <Form>
    <Field label="Pair" disabled={local.off}>
      <TextField bind={local.a} required />
    </Field>
    <TextField bind={local.b} />
  </Form>
</View>"#);
    let f = Frame::root();
    let (form, a, b) = (
        node(&rt, "Form", 0),
        node(&rt, "TextField", 0),
        node(&rt, "TextField", 1),
    );
    assert!(rt.disabled(a, &f));
    assert!(!rt.disabled(b, &f));
    // The disabled field neither stops the submit nor gives a value.
    assert!(rt.form_problems(form, &f).is_empty());
    assert_eq!(rt.form_values(form, &f).field("a"), Value::Null);
    rt.set(&["local".into(), "off".into()], Value::Bool(false))
        .unwrap();
    assert!(!rt.disabled(a, &f));
    assert_eq!(rt.form_problems(form, &f), vec![a]);
}

#[test]
fn a_disabled_form_disables_every_field_and_button() {
    let rt = rt(r#"<View local={{ a: "" }}>
  <Form disabled><TextField bind={local.a} /><Button type="submit">Go</Button></Form>
</View>"#);
    let f = Frame::root();
    assert!(rt.disabled(node(&rt, "TextField", 0), &f));
    assert!(rt.disabled(node(&rt, "Button", 0), &f));
}

#[test]
fn a_read_only_control_takes_no_write_and_runs_no_on_change() {
    let rt = rt(r#"<View local={{ on: true, n: 0, lock: true }}>
  <Switch bind={local.on} readOnly={local.lock} onChange={set(local.n, 1)} />
</View>"#);
    let (f, sw) = (Frame::root(), node(&rt, "Switch", 0));
    assert!(rt.read_only(sw, &f));
    assert!(rt.write_bind(sw, &f, Value::Bool(false)).is_err());
    assert!(
        rt.dispatch(sw, "onChange", &f, Value::Bool(false))
            .is_empty()
    );
    assert_eq!(local(&rt, "on"), Value::Bool(true));
    assert_eq!(local(&rt, "n"), Value::Num(0.0));
    rt.set(&["local".into(), "lock".into()], Value::Bool(false))
        .unwrap();
    assert!(rt.write_bind(sw, &f, Value::Bool(false)).is_ok());
    assert_eq!(local(&rt, "on"), Value::Bool(false));
}

#[test]
fn a_required_checkbox_group_needs_one_ticked() {
    let rt = rt(r#"<View local={{ days: [], odd: "mon" }}>
  <Form>
    <CheckboxGroup bind={local.days} required options={["mon", "tue"]} />
    <CheckboxGroup bind={local.odd} required options={["mon", "tue"]} />
  </Form>
</View>"#);
    let f = Frame::root();
    let form = node(&rt, "Form", 0);
    let (g, odd) = (node(&rt, "CheckboxGroup", 0), node(&rt, "CheckboxGroup", 1));
    // A value that is not a list ticks none.
    assert_eq!(rt.form_problems(form, &f), vec![g, odd]);
    rt.write_bind(g, &f, Value::list(vec![Value::str("tue")]))
        .unwrap();
    assert_eq!(rt.form_problems(form, &f), vec![odd]);
}

#[test]
fn a_required_checkbox_group_counts_only_ticked_options() {
    let rt = rt(r#"<View local={{ days: ["sun"] }}>
  <Form><CheckboxGroup bind={local.days} required options={[{label: "Mon", value: "mon"}, "tue"]} /></Form>
</View>"#);
    let (f, form, g) = (
        Frame::root(),
        node(&rt, "Form", 0),
        node(&rt, "CheckboxGroup", 0),
    );
    // "sun" is no option, so no box is ticked.
    assert_eq!(rt.form_problems(form, &f), vec![g]);
    rt.set(
        &["local".into(), "days".into()],
        Value::list(vec![Value::str("sun"), Value::str("mon")]),
    )
    .unwrap();
    assert!(rt.form_problems(form, &f).is_empty());
}

#[test]
fn a_list_in_a_disabled_group_is_not_reordered() {
    let rt = rt(r#"<View local={{ off: true, items: ["a", "b"] }}>
  <Form disabled={local.off}>
    <For each={local.items} as="it" reorder><Text>{it}</Text></For>
  </Form>
</View>"#);
    let (f, list) = (Frame::root(), node(&rt, "For", 0));
    assert_eq!(rt.reorder(list, &f, &Value::str("a"), 0, 1), Ok(None));
    let ab = Value::list(vec![Value::str("a"), Value::str("b")]);
    assert_eq!(local(&rt, "items"), ab);
    rt.set(&["local".into(), "off".into()], Value::Bool(false))
        .unwrap();
    assert_eq!(
        rt.reorder(list, &f, &Value::str("a"), 0, 1),
        Ok(Some((0, 1)))
    );
}

#[test]
fn a_disabled_form_neither_submits_nor_resets() {
    let rt = rt(r#"<View local={{ off: true, a: "x", sent: 0 }}>
  <Form disabled={local.off} onSubmit={set(local.sent, 1)} onReset={set(local.sent, 2)}>
    <TextField bind={local.a} />
  </Form>
</View>"#);
    let (f, form) = (Frame::root(), node(&rt, "Form", 0));
    rt.set(&["local".into(), "a".into()], Value::str("y"))
        .unwrap();
    assert!(rt.submit(form, &f).is_empty());
    assert!(rt.reset(form, &f).is_empty());
    assert_eq!(local(&rt, "a"), Value::str("y"));
    rt.set(&["local".into(), "off".into()], Value::Bool(false))
        .unwrap();
    rt.reset(form, &f);
    assert_eq!(local(&rt, "a"), Value::str("x"));
}

#[test]
fn a_dialog_in_a_disabled_form_stands_on_its_own() {
    let rt = rt(r#"<View local={{ a: "", b: "", open: true }}>
  <Form disabled>
    <TextField bind={local.a} />
    <Dialog bind={local.open} title="More"><TextField bind={local.b} /></Dialog>
  </Form>
</View>"#);
    let f = Frame::root();
    assert!(rt.disabled(node(&rt, "TextField", 0), &f));
    assert!(!rt.disabled(node(&rt, "TextField", 1), &f));
}
