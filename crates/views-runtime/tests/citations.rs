// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `Cite` marks are numbered in the order their sources are first cited, and `Sources` lists
//! the cited ones first.

use std::rc::Rc;

use views_expr::Value;
use views_ir::{Doc, Limits};
use views_runtime::{DenyAll, Frame, MemoryStore, Runtime};

fn rt(src: &str) -> Runtime {
    let doc = Doc::parse(src, &Limits::default());
    Runtime::new(
        doc,
        Rc::new(DenyAll),
        MemoryStore::handle(),
        Limits::default(),
    )
}

fn text_of(rt: &Runtime, tag: &str, nth: usize) -> String {
    let doc = rt.doc();
    let id = (doc.preorder().into_iter())
        .filter(|id| doc.nodes[id].tag == tag)
        .nth(nth)
        .expect("node");
    rt.runs(id, &Frame::root())
        .iter()
        .map(|r| r.text.as_str())
        .collect()
}

const SRC: &str = r#"<View version="0.1">
  <Text>First<Cite source="b" />, again<Cite source="b" />, then<Cite source="a">, as said</Cite>.</Text>
  <Text>Missing<Cite source="z" />.</Text>
  <Sources items={[{id: "a", title: "A"}, {id: "b", title: "B"}, {id: "c", title: "C"}]} />
</View>"#;

#[test]
fn numbers_follow_first_use() {
    let rt = rt(SRC);
    assert_eq!(
        text_of(&rt, "Text", 0),
        "First[1], again[1], then, as said[2]."
    );
    let order: Vec<(usize, String)> = (rt.sources().into_iter())
        .map(|(n, v)| (n, v.field("id").to_text()))
        .collect();
    assert_eq!(
        order,
        [
            (1, "b".to_string()),
            (2, "a".to_string()),
            (3, "c".to_string())
        ]
    );
}

#[test]
fn a_missing_source_gets_a_question_mark_and_no_link() {
    let rt = rt(SRC);
    assert_eq!(text_of(&rt, "Text", 1), "Missing[?].");
    let doc = rt.doc();
    let id = (doc.preorder().into_iter())
        .filter(|id| doc.nodes[id].tag == "Text")
        .nth(1)
        .expect("text");
    assert!(
        rt.runs(id, &Frame::root())
            .iter()
            .all(|r| r.style.link.is_none())
    );
}

#[test]
fn a_mark_links_to_its_cite_and_the_cite_finds_its_source() {
    let rt = rt(SRC);
    let doc = rt.doc();
    let text = (doc.preorder().into_iter())
        .find(|id| doc.nodes[id].tag == "Text")
        .expect("text");
    let runs = rt.runs(text, &Frame::root());
    let cite = runs
        .iter()
        .find_map(|r| r.style.link)
        .expect("a linked mark");
    let (n, item) = rt.citation(cite, &Frame::root()).expect("cited");
    assert_eq!((n, item.field("title")), (1, Value::str("B")));
}

#[test]
fn fifty_sources_are_numbered_in_their_order_when_none_is_cited() {
    let items: Vec<String> = (0..50)
        .map(|i| format!("{{id: \"s{i}\", title: \"S{i}\"}}"))
        .collect();
    let src = format!(
        r#"<View version="0.1"><Sources items={{[{}]}} /></View>"#,
        items.join(", ")
    );
    let rt = rt(&src);
    let s = rt.sources();
    assert_eq!(s.len(), 50);
    assert_eq!(s[49].0, 50);
    assert_eq!(s[49].1.field("id").to_text(), "s49");
}
