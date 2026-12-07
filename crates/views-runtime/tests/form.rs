// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `Form`: what stops a submit, what a stopped form remembers, and what a reset puts back.

use std::rc::Rc;

use views_ir::{Doc, Limits, NodeId};
use views_runtime::{DenyAll, Frame, MemoryStore, Runtime, Value};

fn rt(src: &str) -> Runtime {
    Runtime::new(
        Doc::parse(src, &Limits::default()),
        Rc::new(DenyAll),
        MemoryStore::handle(),
        Limits::default(),
    )
}

fn node(rt: &Runtime, tag: &str, nth: usize) -> NodeId {
    let mut ids: Vec<NodeId> = rt
        .doc()
        .nodes
        .values()
        .filter(|n| n.tag == tag)
        .map(|n| n.id)
        .collect();
    ids.sort();
    ids[nth]
}

fn local(rt: &Runtime, field: &str) -> Value {
    rt.get(&["local".into(), field.into()])
}

fn put(rt: &Runtime, field: &str, v: Value) {
    rt.set(&["local".into(), field.into()], v).expect("set");
}

const SRC: &str = r#"<View local={{ name: "", age: 30, plan: null, more: false, note: "", sent: 0, cleared: 0 }}>
<Form onSubmit={set(local.sent, local.sent + 1)} onReset={set(local.cleared, local.cleared + 1)}>
  <TextField bind={local.name} required />
  <Card><NumberInput bind={local.age} error={local.age < 18 ? "Too young." : null} /></Card>
  <If when={local.more}><Select bind={local.plan} options={["a", "b"]} required /></If>
  <TextArea bind={local.note} required disabled />
  <Button type="submit">Send</Button>
</Form>
</View>"#;

#[test]
fn an_empty_required_field_stops_the_submit() {
    let rt = rt(SRC);
    let (form, f) = (node(&rt, "Form", 0), Frame::root());
    let name = node(&rt, "TextField", 0);
    assert_eq!(rt.form_problems(form, &f), [name]);
    assert!(!rt.form_stopped(form, &f));
    assert!(rt.submit(form, &f).is_empty());
    assert!(rt.form_stopped(form, &f));
    assert!(rt.field_missing(name, &f));
    assert_eq!(local(&rt, "sent"), Value::Num(0.0));

    // Blanks do not count as a value.
    put(&rt, "name", Value::str("   "));
    assert!(rt.submit(form, &f).is_empty());
    put(&rt, "name", Value::str("Ada"));
    assert!(!rt.field_missing(name, &f));
    assert_eq!(rt.submit(form, &f).len(), 1);
    assert_eq!(local(&rt, "sent"), Value::Num(1.0));
    assert!(!rt.form_stopped(form, &f));
}

#[test]
fn an_error_stops_it_and_hidden_or_disabled_fields_do_not() {
    let rt = rt(SRC);
    let (form, f) = (node(&rt, "Form", 0), Frame::root());
    put(&rt, "name", Value::str("Ada"));
    // The select is hidden, so it is no field of the form now; the text area is disabled,
    // so it stops nothing.
    assert_eq!(rt.form_fields(form, &f).len(), 3);
    assert!(rt.form_problems(form, &f).is_empty());

    put(&rt, "age", Value::Num(12.0));
    assert_eq!(rt.form_problems(form, &f), [node(&rt, "NumberInput", 0)]);
    assert!(rt.submit(form, &f).is_empty());
    put(&rt, "age", Value::Num(40.0));

    put(&rt, "more", Value::Bool(true));
    assert_eq!(rt.form_fields(form, &f).len(), 4);
    assert_eq!(rt.form_problems(form, &f), [node(&rt, "Select", 0)]);
    put(&rt, "plan", Value::str("a"));
    assert_eq!(rt.submit(form, &f).len(), 1);
}

#[test]
fn a_reset_puts_local_fields_back_and_forgets_the_stop() {
    let rt = rt(SRC);
    let (form, f) = (node(&rt, "Form", 0), Frame::root());
    assert!(rt.submit(form, &f).is_empty());
    put(&rt, "name", Value::str("Ada"));
    put(&rt, "age", Value::Num(12.0));
    put(&rt, "sent", Value::Num(7.0));
    assert_eq!(rt.reset(form, &f).len(), 1);
    assert_eq!(local(&rt, "name"), Value::str(""));
    assert_eq!(local(&rt, "age"), Value::Num(30.0));
    // State that no field of the form is bound to is left alone.
    assert_eq!(local(&rt, "sent"), Value::Num(7.0));
    assert_eq!(local(&rt, "cleared"), Value::Num(1.0));
    assert!(!rt.form_stopped(form, &f));
}

#[test]
fn each_row_of_a_list_is_checked_and_shared_state_is_not_reset() {
    let src = r#"<View local={{ rows: [{ n: "a" }, { n: "" }], ok: 0 }} shared={{ title: "" }}>
<Form onSubmit={set(local.ok, 1)}>
  <TextField bind={shared.title} />
  <For each={local.rows} as="row"><TextField bind={row.n} required /></For>
</Form></View>"#;
    let rt = rt(src);
    let (form, f) = (node(&rt, "Form", 0), Frame::root());
    let fields = rt.form_fields(form, &f);
    assert_eq!(fields.len(), 3);
    assert!(!rt.field_missing(fields[1].0, &fields[1].1));
    assert!(rt.field_missing(fields[2].0, &fields[2].1));
    assert!(rt.submit(form, &f).is_empty());

    let row = ["local".into(), "rows".into(), "1".into(), "n".into()];
    rt.set(&row, Value::str("b")).expect("set");
    rt.set(&["shared".into(), "title".into()], Value::str("Kept"))
        .expect("set");
    assert_eq!(rt.submit(form, &f).len(), 1);
    rt.reset(form, &f);
    assert_eq!(rt.get(&row), Value::str(""));
    assert_eq!(
        rt.get(&["shared".into(), "title".into()]),
        Value::str("Kept")
    );
}

#[test]
fn two_forms_and_a_form_without_actions_keep_apart() {
    let src = r#"<View local={{ a: "", b: "x" }}>
<Form><TextField bind={local.a} required /></Form>
<Form><TextField bind={local.b} required /></Form></View>"#;
    let rt = rt(src);
    let f = Frame::root();
    let (one, two) = (node(&rt, "Form", 0), node(&rt, "Form", 1));
    assert!(rt.submit(one, &f).is_empty());
    assert!(rt.submit(two, &f).is_empty());
    assert!(rt.form_stopped(one, &f));
    assert!(!rt.form_stopped(two, &f));
    // A node that is no form has no fields and nothing to run.
    assert!(rt.form_fields(node(&rt, "TextField", 0), &f).is_empty());
}

#[test]
fn fields_in_every_tab_and_section_belong_to_the_form() {
    let rt = rt(r#"<View local={{ a: "x", b: "", c: "" }}>
<Form>
  <Tabs><Tab label="One"><TextField bind={local.a} required /></Tab>
  <Tab label="Two"><TextField bind={local.b} required /></Tab></Tabs>
  <Accordion><Section title="More"><TextArea bind={local.c} required /></Section></Accordion>
</Form>
</View>"#);
    let (form, f) = (node(&rt, "Form", 0), Frame::root());
    assert_eq!(rt.form_fields(form, &f).len(), 3);
    assert_eq!(
        rt.form_problems(form, &f),
        [node(&rt, "TextField", 1), node(&rt, "TextArea", 0)]
    );
}
