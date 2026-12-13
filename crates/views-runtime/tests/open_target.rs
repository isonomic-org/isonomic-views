// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `open(target)` hands the host the target's text unchanged, with the kind the runtime read
//! in it: a document, a record, an address or something else. The runtime never filters.

use std::{cell::RefCell, rc::Rc};

use views_ir::{Doc, Limits};
use views_runtime::{
    Effect, Frame, Host, HostError, MemoryStore, OpenTarget, Runtime, TargetKind, Value,
    target_kind,
};

/// Grants documents and records, refuses the rest, and keeps what it was given.
#[derive(Default)]
struct ByKind(RefCell<Vec<(String, TargetKind)>>);

impl Host for ByKind {
    fn open_target(&self, t: &OpenTarget<'_>) -> Result<(), HostError> {
        self.0.borrow_mut().push((t.text.into(), t.kind));
        match t.kind {
            TargetKind::Document | TargetKind::Record => Ok(()),
            _ => Err(HostError::Denied(format!("opening '{}'", t.text))),
        }
    }
}

fn press(src: &str, host: Rc<dyn Host>) -> (Runtime, Vec<Effect>) {
    let rt = Runtime::new(
        Doc::parse(src, &Limits::default()),
        host,
        MemoryStore::handle(),
        Limits::default(),
    );
    let button = rt
        .doc()
        .preorder()
        .into_iter()
        .find(|id| rt.doc().nodes[id].tag == "Button")
        .unwrap();
    let eff = rt.dispatch(button, "onClick", &Frame::root(), Value::Null);
    (rt, eff)
}

#[test]
fn open_targets_are_sorted_into_the_written_kinds() {
    use TargetKind::*;
    for (t, want) in [
        ("orders:42", Record),
        ("orders:A-7.2", Record),
        ("doc:plan", Document),
        ("DOC:plan", Document),
        ("https://example.test", Address),
        ("http://example.test/a?b=1#c", Address),
        ("mailto:a@example.test", Address),
        ("javascript:x", Other),
        ("javascript:alert(1)", Other),
        ("file:///etc/passwd", Other),
        ("data:text/html,x", Other),
        ("https:", Other),
        ("https:///x", Other),
        ("mailto:nobody", Other),
        ("orders:", Other),
        (":42", Other),
        ("orders:4 2", Other),
        (" doc:plan", Other),
        ("doc:a\nb", Other),
        ("doc:../x", Other),
        ("3", Other),
        ("", Other),
    ] {
        assert_eq!(target_kind(t), want, "{t:?}");
    }
}

#[test]
fn the_host_gets_the_text_unchanged_with_its_kind() {
    let host = Rc::new(ByKind::default());
    let (rt, eff) = press(
        r#"<View local={{ n: 0 }}><Button onClick={open("orders:42"); open("https://example.test/?q=" + "a b"); open("javascript:x"); open(3); set(local.n, 1)}>Go</Button></View>"#,
        host.clone(),
    );
    assert_eq!(
        host.0.borrow().as_slice(),
        [
            ("orders:42".to_string(), TargetKind::Record),
            ("https://example.test/?q=a b".into(), TargetKind::Other),
            ("javascript:x".into(), TargetKind::Other),
            ("3".into(), TargetKind::Other),
        ]
    );
    let oks: Vec<_> = eff
        .iter()
        .filter_map(|e| match e {
            Effect::Host { ok, .. } => Some(*ok),
            _ => None,
        })
        .collect();
    assert_eq!(oks, [true, false, false, false]);
    // A refused open does not stop the list.
    assert_eq!(rt.get(&["local".into(), "n".into()]), Value::Num(1.0));
}

/// A host that only implements `open` still gets every target, as before.
#[test]
fn a_host_without_kinds_still_gets_the_text() {
    #[derive(Default)]
    struct Plain(RefCell<Vec<String>>);
    impl Host for Plain {
        fn open(&self, target: &str) -> Result<(), HostError> {
            self.0.borrow_mut().push(target.into());
            Ok(())
        }
    }
    let host = Rc::new(Plain::default());
    press(
        r#"<View><Button onClick={open("javascript:x"); open("doc:1")}>Go</Button></View>"#,
        host.clone(),
    );
    assert_eq!(host.0.borrow().as_slice(), ["javascript:x", "doc:1"]);
}
