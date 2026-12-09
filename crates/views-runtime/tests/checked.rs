// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `Runtime::checked_text`: a value the renderer checks against a set only it knows (an icon
//! name from an expression) leaves one warning per node and loop instance, which follows the
//! value.

use std::rc::Rc;

use views_expr::Value;
use views_ir::{Doc, Limits, NodeId};
use views_runtime::{DenyAll, Frame, MemoryStore, Runtime};

fn runtime(src: &str) -> Runtime {
    Runtime::new(
        Doc::parse(src, &Limits::default()),
        Rc::new(DenyAll),
        MemoryStore::handle(),
        Limits::default(),
    )
}

fn nodes(rt: &Runtime, tag: &str) -> Vec<NodeId> {
    let doc = rt.doc();
    doc.preorder()
        .into_iter()
        .filter(|id| doc.nodes[id].is(tag))
        .collect()
}

/// Wrong unless the text is `star` or `bell`.
fn known(n: &str) -> Option<(String, String)> {
    (!matches!(n, "star" | "bell")).then(|| (format!("'{n}' is unknown"), "try star".into()))
}

fn path(p: &str) -> Vec<String> {
    p.split('.').map(str::to_string).collect()
}

/// Given an icon whose name comes from an expression with a wrong value, one with a null
/// value and one whose wrong name is a literal, when each is checked, then only the first has
/// a `bad-value` warning, on that node, with the message and hint the check gave.
#[test]
fn a_wrong_value_from_an_expression_is_one_warning_on_its_node() {
    let rt = runtime(
        r#"<View version="0.1" local={{ i: "trash-2", none: null }}>
  <Icon name={local.i} />
  <Icon name={local.none} />
  <Icon name="trash-2" />
</View>"#,
    );
    let f = Frame::root();
    let ids = nodes(&rt, "Icon");
    assert_eq!(
        rt.checked_text(ids[0], "name", &f, known).as_deref(),
        Some("trash-2")
    );
    assert_eq!(rt.checked_text(ids[1], "name", &f, known), None);
    assert_eq!(
        rt.checked_text(ids[2], "name", &f, known).as_deref(),
        Some("trash-2")
    );
    let d = rt.diagnostics();
    assert_eq!(d.len(), 1, "{d:?}");
    assert_eq!(d[0].code, "bad-value");
    assert_eq!(d[0].node, Some(ids[0]));
    assert_eq!(d[0].message, "name: 'trash-2' is unknown");
    assert_eq!(d[0].hint.as_deref(), Some("try star"));
}

/// Given a checked name that goes from right to wrong to right and then to null, when it is
/// checked after each change, then the warning comes, stays one while the value changes
/// between wrong names, and goes.
#[test]
fn the_warning_follows_the_value() {
    let rt = runtime(r#"<View version="0.1" local={{ i: "star" }}><Icon name={local.i} /></View>"#);
    let f = Frame::root();
    let id = nodes(&rt, "Icon")[0];
    let check = |want: usize| {
        rt.checked_text(id, "name", &f, known);
        assert_eq!(rt.diagnostics().len(), want, "{:?}", rt.diagnostics());
    };
    check(0);
    rt.set(&path("local.i"), Value::str("no-such-icon"))
        .expect("set");
    check(1);
    rt.set(&path("local.i"), Value::str("other")).expect("set");
    check(1);
    assert!(rt.diagnostics()[0].message.contains("'other'"));
    rt.set(&path("local.i"), Value::str("bell")).expect("set");
    check(0);
    rt.set(&path("local.i"), Value::str("x")).expect("set");
    check(1);
    rt.set(&path("local.i"), Value::Null).expect("set");
    check(0);
}

/// Given an icon in a `For` whose items are a wrong name and a right one, when each instance
/// is checked, then the wrong instance keeps its warning whatever the order; when the list
/// shrinks and the gone instance is dropped through `keep_text_images`, the warning goes.
#[test]
fn each_loop_instance_has_its_own_warning() {
    let rt = runtime(
        r#"<View version="0.1" local={{ names: ["nope", "star"] }}>
  <For each={local.names} as="n"><Icon name={n} /></For>
</View>"#,
    );
    let each = nodes(&rt, "For")[0];
    let id = nodes(&rt, "Icon")[0];
    let frames = rt.for_frames(each, &Frame::root());
    assert_eq!(frames.len(), 2);
    for f in &frames {
        rt.checked_text(id, "name", f, known);
    }
    assert_eq!(
        rt.diagnostics().len(),
        1,
        "the wrong one is not cleared by the right one"
    );
    for f in frames.iter().rev() {
        rt.checked_text(id, "name", f, known);
    }
    assert_eq!(rt.diagnostics().len(), 1);
    let kept = frames[1].inst.clone();
    rt.keep_text_images(|_, inst| *inst == kept);
    assert!(rt.diagnostics().is_empty(), "{:?}", rt.diagnostics());
}

/// Given a number where a name is checked, when it is checked, then its text is checked like
/// any other text.
#[test]
fn a_number_is_checked_as_its_text() {
    let rt = runtime(r#"<View version="0.1" local={{ i: 2 }}><Icon name={local.i} /></View>"#);
    let id = nodes(&rt, "Icon")[0];
    assert_eq!(
        rt.checked_text(id, "name", &Frame::root(), known)
            .as_deref(),
        Some("2")
    );
    assert_eq!(rt.diagnostics().len(), 1);
}

/// Given an icon with a wrong name from an expression, as under an `If` that turns false,
/// when a frame checks it and the next frame does not draw it, then the warning stays after
/// the first frame and goes after the second.
#[test]
fn a_warning_goes_when_its_node_is_not_drawn() {
    let rt = runtime(r#"<View version="0.1" local={{ i: "nope" }}><Icon name={local.i} /></View>"#);
    let id = nodes(&rt, "Icon")[0];
    rt.checked_text(id, "name", &Frame::root(), known);
    rt.keep_text_images(|_, _| true);
    assert_eq!(rt.diagnostics().len(), 1, "checked this frame");
    rt.keep_text_images(|_, _| true);
    assert!(rt.diagnostics().is_empty(), "{:?}", rt.diagnostics());
}
