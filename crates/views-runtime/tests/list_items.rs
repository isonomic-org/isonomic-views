// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The items of a `List` whose children draw them: one frame per item with `item` and
//! `index`, styled runs per item, and a value from an item always shown as written.

use std::rc::Rc;

use views_expr::Value;
use views_ir::{Doc, Limits, NodeId};
use views_runtime::{DenyAll, Frame, MemoryStore, Runtime};

const SRC: &str = r#"<View local={{ people: [{name: "Ada"}, {name: "<Strong>Lin</Strong>"}] }}>
  <List key="team" items={local.people}><Strong>{item.name}</Strong> is {index + 1}</List>
</View>"#;

fn rt(src: &str) -> Runtime {
    Runtime::new(
        Doc::parse(src, &Limits::default()),
        Rc::new(DenyAll),
        MemoryStore::handle(),
        Limits::default(),
    )
}

fn list(rt: &Runtime) -> NodeId {
    rt.doc()
        .preorder()
        .into_iter()
        .find(|id| rt.doc().nodes[id].tag == "List")
        .expect("a list")
}

/// Given a list of two records, when its frames are made, then each holds its item and its
/// position, has its own instance, and the List's own `key` keys no item (no warning).
#[test]
fn each_item_gets_its_own_frame() {
    let rt = rt(SRC);
    let id = list(&rt);
    let frames = rt.list_frames(id, &Frame::root());
    assert_eq!(frames.len(), 2);
    assert_eq!(frames[1].var("index"), Some(&Value::Num(1.0)));
    assert_eq!(
        frames[0].var("item").map(|v| v.field("name").to_text()),
        Some("Ada".to_string())
    );
    assert_ne!(frames[0].inst, frames[1].inst);
    assert!(rt.diagnostics().is_empty(), "{:?}", rt.diagnostics());
}

/// Given an item whose value holds a tag, when its runs are read, then the template's tag
/// styles it and the value's characters are shown as written.
#[test]
fn runs_come_from_the_template_never_from_a_value() {
    let rt = rt(SRC);
    let id = list(&rt);
    let frames = rt.list_frames(id, &Frame::root());
    let runs = rt.runs(id, &frames[1]);
    assert_eq!(runs[0].text, "<Strong>Lin</Strong>");
    assert!(runs[0].style.strong);
    assert_eq!(runs[1].text, " is 2");
    assert!(!runs[1].style.strong);
}

/// Given the view streaming in a byte at a time, when each prefix is read, then the List
/// keeps the ID it has once its tag is complete, and no prefix panics.
#[test]
fn the_list_keeps_its_id_while_streaming() {
    let whole = list(&rt(SRC));
    let start = SRC.find("<List ").expect("list") + "<List ".len();
    for end in start..=SRC.len() {
        let r = rt(&SRC[..end]);
        let id = list(&r);
        for f in r.list_frames(id, &Frame::root()) {
            let _ = r.runs(id, &f);
        }
        if end > SRC.find("<Strong>{item").expect("children") {
            assert_eq!(id, whole, "at {end}");
        }
    }
}
