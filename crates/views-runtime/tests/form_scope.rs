// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `form` inside a `Form`: `valid`, `dirty` and `errors` as formulas read them.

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

fn put(rt: &Runtime, field: &str, v: Value) {
    rt.set(&["local".into(), field.into()], v).expect("set");
}

fn view(local: &str, body: &str) -> String {
    format!("<View version=\"0.1\" local={{{{ {local} }}}}>{body}</View>")
}

/// What the `nth` `Text` shows.
fn shown(rt: &Runtime, nth: usize) -> String {
    rt.text(node(rt, "Text", nth), &Frame::root())
}

#[test]
fn form_valid_follows_the_rules_now() {
    let rt = rt(&view(
        "s: \"\"",
        "<Form><TextField bind={local.s} required /><Text>{form.valid}</Text></Form>",
    ));
    assert_eq!(shown(&rt, 0), "false");
    put(&rt, "s", Value::str("x"));
    assert_eq!(shown(&rt, 0), "true");
    put(&rt, "s", Value::str(""));
    assert_eq!(shown(&rt, 0), "false");
}

#[test]
fn form_dirty_compares_with_what_the_view_declared() {
    let rt = rt(&view(
        "s: \"Ada\", n: 2",
        "<Form><TextField bind={local.s} /><NumberInput bind={local.n} /><Text>{form.dirty}</Text></Form>",
    ));
    assert_eq!(shown(&rt, 0), "false");
    put(&rt, "n", Value::Num(3.0));
    assert_eq!(shown(&rt, 0), "true");
    put(&rt, "n", Value::Num(2.0));
    assert_eq!(shown(&rt, 0), "false");
}

#[test]
fn form_errors_lists_each_wrong_fields_line_in_order() {
    let rt = rt(&view(
        "a: \"\", b: 5, c: \"\"",
        "<Form>\
           <TextField bind={local.a} required />\
           <NumberInput bind={local.b} error={local.b > 3 ? \"Three at most.\" : null} />\
           <TextField bind={local.c} required disabled />\
           <Text>{join(form.errors, \"|\")}</Text>\
           <Text>{len(form.errors)}</Text>\
         </Form>",
    ));
    assert_eq!(shown(&rt, 0), "This field is required.|Three at most.");
    assert_eq!(shown(&rt, 1), "2");
    put(&rt, "a", Value::str("x"));
    put(&rt, "b", Value::Num(1.0));
    assert_eq!(shown(&rt, 0), "");
    assert_eq!(shown(&rt, 1), "0");
}

#[test]
fn a_button_reads_form_in_its_props_and_its_actions() {
    let rt = rt(&view(
        "s: \"\", seen: null",
        "<Form><TextField bind={local.s} required />\
         <Button disabled={!form.valid} onClick={set(local.seen, form.valid)}>Go</Button></Form>",
    ));
    let b = node(&rt, "Button", 0);
    let f = Frame::root();
    assert_eq!(rt.eval(b, "disabled", &f), Value::Bool(true));
    rt.dispatch(b, "onClick", &f, Value::Null);
    assert_eq!(rt.get(&["local".into(), "seen".into()]), Value::Bool(false));
    put(&rt, "s", Value::str("x"));
    assert_eq!(rt.eval(b, "disabled", &f), Value::Bool(false));
}

#[test]
fn a_field_error_that_reads_form_gets_null_and_does_not_loop() {
    let rt = rt(&view(
        "s: \"\"",
        "<Form><TextField bind={local.s} error={form == null ? null : \"x\"} />\
         <Text>{form.valid}</Text></Form>",
    ));
    assert_eq!(shown(&rt, 0), "true");
}

#[test]
fn the_nearest_form_is_read_and_a_loop_variable_hides_it() {
    let rt = rt(&view(
        "a: \"\", b: \"x\", rows: [\"r\"]",
        "<Form><TextField bind={local.a} required />\
           <Form><TextField bind={local.b} required /><Text>{form.valid}</Text></Form>\
           <For each={local.rows} as=\"form\"><Text>{form}</Text></For>\
         </Form>",
    ));
    assert_eq!(shown(&rt, 0), "true");
    let f = rt.for_frames(node(&rt, "For", 0), &Frame::root()).remove(0);
    assert_eq!(rt.text(node(&rt, "Text", 1), &f), "r");
}

#[test]
fn outside_a_form_there_is_no_form() {
    let rt = rt(&view("", "<Text>{form.valid}</Text>"));
    assert_eq!(shown(&rt, 0), "");
}
