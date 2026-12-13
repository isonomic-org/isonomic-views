// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! A loop whose list is edited in the source: every row reads the item it has now, never
//! the value it cached for the item it had before.

use std::rc::Rc;

use views_ir::{Artifact, Limits, NodeId};
use views_runtime::{DenyAll, Frame, MemoryStore, Runtime};

fn rows(list: &str) -> String {
    format!(
        "<View version=\"0.1\">\n  <For each={{{list}}} as=\"r\"><Text>{{r}}</Text></For>\n  <Text>Fixed text</Text>\n</View>"
    )
}

fn shown(rt: &Runtime) -> Vec<String> {
    let d = rt.doc();
    let find = |tag: &str| -> NodeId {
        (d.preorder().into_iter())
            .find(|i| d.nodes[i].tag == tag)
            .expect("node")
    };
    let (each, text) = (find("For"), find("Text"));
    let (frames, _) = rt.for_items(each, &Frame::root());
    frames.iter().map(|f| rt.text(text, f)).collect()
}

/// A row removed from the middle of a literal list: the row in its place shows the next
/// item, not the removed one.
#[test]
fn a_row_removed_from_an_edited_list_is_gone() {
    let mut a = Artifact::create(&rows(r#"["Alpha", "Beta", "Gamma"]"#), Limits::default());
    let mut rt = Runtime::new(
        a.doc().clone(),
        Rc::new(DenyAll),
        MemoryStore::handle(),
        Limits::default(),
    );
    assert_eq!(shown(&rt), ["Alpha", "Beta", "Gamma"]);
    let p = a.replace_source(rows(r#"["Alpha", "Gamma"]"#));
    rt.apply(a.doc(), &p);
    assert_eq!(shown(&rt), ["Alpha", "Gamma"]);
    let p = a.replace_source(rows(r#"["Gamma", "Alpha", "Delta"]"#));
    rt.apply(a.doc(), &p);
    assert_eq!(shown(&rt), ["Gamma", "Alpha", "Delta"]);
}

/// Renaming the loop variable reaches the rows too.
#[test]
fn a_renamed_loop_variable_reaches_its_rows() {
    let src = |name: &str| {
        format!(
            "<View version=\"0.1\" local={{{{ x: 1 }}}}>\n  <For each={{[\"a\", \"b\"]}} as=\"{name}\"><Text>{{r}}</Text></For>\n</View>"
        )
    };
    let mut a = Artifact::create(&src("r"), Limits::default());
    let mut rt = Runtime::new(
        a.doc().clone(),
        Rc::new(DenyAll),
        MemoryStore::handle(),
        Limits::default(),
    );
    assert_eq!(shown(&rt), ["a", "b"]);
    let p = a.replace_source(src("s"));
    rt.apply(a.doc(), &p);
    assert_eq!(shown(&rt), ["", ""]);
}
