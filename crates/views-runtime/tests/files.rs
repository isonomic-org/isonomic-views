// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `FileInput`: files come from the host as names, sizes, types and asset handles, and only
//! those of the declared types and size are kept.

use std::{collections::BTreeMap, rc::Rc};

use views_expr::Value;
use views_ir::{Doc, Limits, NodeId};
use views_runtime::{
    DenyAll, Effect, FixtureHost, Frame, Host, HostError, MemoryStore, Runtime, size_text, takes,
};

fn rt(src: &str, host: Rc<dyn Host>) -> Runtime {
    Runtime::new(
        Doc::parse(src, &Limits::default()),
        host,
        MemoryStore::handle(),
        Limits::default(),
    )
}

fn input(rt: &Runtime) -> NodeId {
    rt.doc()
        .preorder()
        .into_iter()
        .find(|id| rt.doc().nodes[id].tag == "FileInput")
        .unwrap()
}

fn file(name: &str, size: f64, kind: &str) -> Value {
    let mut m = BTreeMap::new();
    m.insert("name".to_string(), Value::str(name));
    m.insert("size".to_string(), Value::Num(size));
    m.insert("type".to_string(), Value::str(kind));
    m.insert("asset".to_string(), Value::str(format!("file:{name}")));
    Value::map(m)
}

const ONE: &str = r#"<View><FileInput bind={local.f} label="Report" accept=".pdf, text/csv" maxSize={1000} onChange={set(local.n, 1)} /></View>"#;

#[test]
fn a_chosen_file_is_stored_without_its_path() {
    let host = Rc::new(FixtureHost::default().with_files(Value::list(vec![file(
        "/files/a/q3.pdf",
        800.0,
        "application/pdf",
    )])));
    let rt = rt(ONE, host);
    let id = input(&rt);
    rt.pick_files(id, &Frame::root(), &[]);
    let f = rt.state("local.f");
    assert_eq!(f.field("name"), Value::str("q3.pdf"));
    assert_eq!(f.field("size"), Value::Num(800.0));
    assert_eq!(f.field("asset"), Value::str("file:/files/a/q3.pdf"));
    assert_eq!(rt.state("local.n"), Value::Num(1.0), "onChange ran");
}

#[test]
fn files_of_another_type_or_too_large_are_not_kept() {
    let host = Rc::new(FixtureHost::default().with_files(Value::list(vec![
        file("big.pdf", 5000.0, "application/pdf"),
        file("photo.png", 10.0, "image/png"),
    ])));
    let rt = rt(ONE, host);
    let id = input(&rt);
    rt.pick_files(id, &Frame::root(), &[]);
    assert_eq!(rt.state("local.f"), Value::Null);
    let d = rt.diagnostics();
    assert!(d.iter().any(|d| d.code == "limit-file"), "{d:?}");
    assert!(d.iter().any(|d| d.message.contains("big.pdf")), "{d:?}");
}

#[test]
fn a_refusal_leaves_a_warning_and_nothing_stored() {
    let rt = rt(ONE, Rc::new(DenyAll));
    let id = input(&rt);
    let out = rt.pick_files(id, &Frame::root(), &[]);
    assert!(matches!(&out[0], Effect::Host { ok: false, .. }), "{out:?}");
    assert!(rt.diagnostics().iter().any(|d| d.code == "host-denied"));
    assert_eq!(rt.state("local.f"), Value::Null);
}

#[test]
fn a_later_answer_is_stored_when_it_comes() {
    let host = Rc::new(FixtureHost::default());
    let rt = rt(ONE, host.clone());
    let id = input(&rt);
    let out = rt.pick_files(id, &Frame::root(), &["/tmp/x.csv".into()]);
    let ticket = match out.as_slice() {
        [Effect::Waiting { ticket, .. }] => *ticket,
        other => panic!("{other:?}"),
    };
    assert_eq!(host.asked.borrow()[0], (ticket, "files".to_string()));
    rt.files_chosen(ticket, Ok(file("x.csv", 3.0, "text/csv")));
    assert_eq!(rt.state("local.f").field("name"), Value::str("x.csv"));
    // A second answer to the same ticket changes nothing.
    rt.files_chosen(ticket, Ok(file("y.csv", 3.0, "text/csv")));
    assert_eq!(rt.state("local.f").field("name"), Value::str("x.csv"));
}

#[test]
fn a_later_refusal_is_a_warning() {
    let host = Rc::new(FixtureHost::default());
    let rt = rt(ONE, host);
    let id = input(&rt);
    let Effect::Waiting { ticket, .. } = rt.pick_files(id, &Frame::root(), &[])[0].clone() else {
        panic!()
    };
    rt.files_chosen(ticket, Err(HostError::Denied("files".into())));
    assert!(rt.diagnostics().iter().any(|d| d.code == "host-denied"));
}

#[test]
fn several_files_with_multiple() {
    let src =
        r#"<View><FileInput bind={local.fs} label="Photos" accept="image/*" multiple /></View>"#;
    let many: Vec<Value> = (0..25)
        .map(|i| file(&format!("p{i}.jpg"), 1.0, "image/jpeg"))
        .collect();
    let host = Rc::new(FixtureHost::default().with_files(Value::list(many)));
    let rt = rt(src, host);
    let id = input(&rt);
    rt.pick_files(id, &Frame::root(), &[]);
    match rt.state("local.fs") {
        Value::List(l) => assert_eq!(l.len(), 20),
        other => panic!("{other:?}"),
    }
    assert!(rt.diagnostics().iter().any(|d| d.code == "limit-file"));
}

#[test]
fn a_disabled_input_asks_nothing() {
    let src = r#"<View><FileInput bind={local.f} label="R" disabled /></View>"#;
    let host = Rc::new(FixtureHost::default());
    let rt = rt(src, host.clone());
    assert!(rt.pick_files(input(&rt), &Frame::root(), &[]).is_empty());
    assert!(host.asked.borrow().is_empty());
}

#[test]
fn types_and_sizes() {
    let accept = vec![
        ".pdf".to_string(),
        "image/*".to_string(),
        "text/csv".to_string(),
    ];
    assert!(takes(&accept, "A.PDF", ""));
    assert!(takes(&accept, "x", "image/webp"));
    assert!(takes(&accept, "x", "text/csv"));
    assert!(!takes(&accept, "x.txt", "text/plain"));
    assert!(takes(&[], "anything", ""));
    assert_eq!(size_text(2 * 1024 * 1024), "2 MB");
    assert_eq!(size_text(1536), "1.5 KB");
    assert_eq!(size_text(1000), "1000 bytes");
}
