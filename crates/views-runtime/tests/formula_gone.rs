// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The error of a formula goes with the formula, and follows its node: an edit that takes a
//! broken prop away (or makes it literal text), or a source cut back to before the prop was
//! written, leaves no error behind, whether the runtime takes the change as patches or as a
//! whole map; and an error drawn over its node moves and grows with the node. Found by the
//! seeded `patches` rule (`seeded_runtime.rs`, seed 0xc4f33c9a4bf2a55).

use std::rc::Rc;

use views_ir::{Artifact, Limits};
use views_runtime::{DenyAll, Frame, MemoryStore, Runtime};

const HEAD: &str = "<View version=\"0.1\" local={{ on: false }}>\n";

fn read_all(rt: &Runtime) {
    let doc = rt.doc().clone();
    for id in doc.preorder() {
        for p in doc.nodes[&id].bindings.keys() {
            rt.eval(id, p, &Frame::root());
        }
    }
}

/// The codes and spans after `before` becomes `after`: taken as patches, and as a map.
fn after_change(before: &str, after: &str) -> [Vec<String>; 2] {
    let limits = Limits::default();
    let mut art = Artifact::create(&format!("{HEAD}{before}"), limits);
    let start = || {
        Runtime::new(
            art.doc().clone(),
            Rc::new(DenyAll),
            MemoryStore::handle(),
            limits,
        )
    };
    let (mut patched, mut whole) = (start(), start());
    read_all(&patched);
    read_all(&whole);
    let p = art.replace_source(format!("{HEAD}{after}"));
    patched.apply(art.doc(), &p);
    whole.set_doc(art.doc().clone());
    [&patched, &whole].map(|rt| {
        read_all(rt);
        let at = |d: &views_ir::Diagnostic| d.span.map(|s| (s.start, s.end));
        rt.diagnostics()
            .iter()
            .map(|d| format!("{} {:?}", d.code, at(d)))
            .collect()
    })
}

/// Given a node with a broken formula, when an edit removes the prop, makes it literal, or
/// cuts the source back to before the prop ended, then its `expr-syntax` goes.
#[test]
fn a_removed_or_unwritten_formula_takes_its_error_along() {
    for (before, after) in [
        ("<Card x={.on} />", "<Card />"),
        ("<Card x={1/} />", "<Card y={2} />"),
        ("<Card x={1/} />", "<Card x=\"1/\" />"),
        ("<Card x={.on} />", "<Card x={.on"),
        ("<Card x={.on && 1} />", "<Card x={.on && 1"),
    ] {
        for (how, codes) in ["patches", "map"].iter().zip(after_change(before, after)) {
            assert!(codes.is_empty(), "{before} -> {after}, as {how}: {codes:?}");
        }
    }
}

/// Given a node with a broken formula, when it is still open and text is added inside it,
/// or an edit before it moves it, then its error covers the node where it now is.
#[test]
fn an_error_follows_its_node() {
    let start = HEAD.len();
    let open = "<Card x={.on}>";
    let grown = "<Card x={.on}><Text>a</Text>";
    let span = format!("expr-syntax Some(({start}, {}))", start + grown.len());
    for codes in after_change(open, grown) {
        assert_eq!(codes, std::slice::from_ref(&span));
    }
    let moved = format!("<Text>b</Text>{grown}");
    let from = start + "<Text>b</Text>".len();
    let span = format!("expr-syntax Some(({from}, {}))", start + moved.len());
    for codes in after_change(grown, &moved) {
        assert_eq!(codes, std::slice::from_ref(&span));
    }
}
