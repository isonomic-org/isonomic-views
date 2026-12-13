// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `Field` in a `Form`: its own `error` stops a submit; `required` alone does not; the
//! controls inside are checked as anywhere in the form.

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

fn node(rt: &Runtime, tag: &str) -> NodeId {
    rt.doc()
        .nodes
        .values()
        .find(|n| n.tag == tag)
        .expect(tag)
        .id
}

const SRC: &str = r#"<View local={{ w: 50, s: "x" }}>
<Form>
  <Field label="Size" required error={local.w > 10 ? "Too wide." : null}>
    <NumberInput bind={local.w} />
    <TextField bind={local.s} required />
  </Field>
</Form>
</View>"#;

#[test]
fn a_field_error_stops_the_submit_and_required_alone_does_not() {
    let rt = rt(SRC);
    let (form, field, f) = (node(&rt, "Form"), node(&rt, "Field"), Frame::root());
    assert_eq!(rt.form_problems(form, &f), [field]);
    assert!(rt.field_problem(field, &f).is_none());
    rt.set(&["local".into(), "w".into()], Value::Num(5.0))
        .expect("set");
    assert!(rt.form_problems(form, &f).is_empty());
    // A control inside is checked as anywhere in the form.
    rt.set(&["local".into(), "s".into()], Value::str(""))
        .expect("set");
    assert_eq!(rt.form_problems(form, &f), [node(&rt, "TextField")]);
    // The field holds no value of its own.
    let values = rt.form_values(form, &f);
    assert_eq!(values.field("w"), Value::Num(5.0));
}
