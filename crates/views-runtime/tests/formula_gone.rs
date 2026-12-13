// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The error of a formula goes with the formula, and follows its node: an edit that takes a
//! broken prop away (or makes it literal text), or a source cut back to before the prop was
//! written, leaves no error behind, whether the runtime takes the change as patches or as a
//! whole map; and an error drawn over its node moves and grows with the node. Found by the
//! seeded `patches` rule (`seeded_runtime.rs`, seeds 0xc4f33c9a4bf2a55, 0xbfa72df71fcb216e,
//! 0xb5dfb9d3d07fc0bd and 0x635130f12da0cc2f).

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
    after_changes(before, &[after])
}

/// The same after `before` becomes each of `after` in turn.
fn after_changes(before: &str, after: &[&str]) -> [Vec<String>; 2] {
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
    for next in after {
        let p = art.replace_source(format!("{HEAD}{next}"));
        patched.apply(art.doc(), &p);
        whole.set_doc(art.doc().clone());
        read_all(&patched);
        read_all(&whole);
    }
    [&patched, &whole].map(|rt| {
        read_all(rt);
        let at = |d: &views_ir::Diagnostic| d.span.map(|s| (s.start, s.end));
        rt.diagnostics()
            .iter()
            .map(|d| format!("{} {:?}", d.code, at(d)))
            .collect()
    })
}

/// Given a node with a broken formula, when an edit removes the prop, makes it literal,
/// cuts the source back to before the prop ended, or leaves a formula not yet finished in an
/// open node, then its `expr-syntax` goes.
#[test]
fn a_removed_or_unwritten_formula_takes_its_error_along() {
    for (before, after) in [
        ("<Card x={.on} />", "<Card />"),
        ("<Card x={1/} />", "<Card y={2} />"),
        ("<Card x={1/} />", "<Card x=\"1/\" />"),
        ("<Card x={.on} />", "<Card x={.on"),
        ("<Card x={.on && 1} />", "<Card x={.on && 1"),
        // Still open, and the new text is a formula not yet finished: held back, and the
        // old text's error goes (seed 0xb5dfb9d3d07fc0bd).
        ("<Card x={1 é}>", "<Card x={1 +}>"),
        // The same unfinished text, its node complete, then open again after a cut: held
        // back again (seed 0x635130f12da0cc2f).
        ("<Card x={1 +} />", "<Card x={1 +}"),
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

/// Given a broken formula whose prop an edit took away, when the same text is written back,
/// then its error is reported again (seed 0xbfa72df71fcb216e of the `patches` rule).
#[test]
fn a_formula_written_back_is_reported_again() {
    let broken = "<Card x={.on} />";
    for after in [["<Card />", broken], ["<Card x={.on", broken]] {
        for codes in after_changes(broken, &after) {
            let span = (HEAD.len(), HEAD.len() + broken.len());
            assert_eq!(codes, [format!("expr-syntax Some({span:?})")], "{after:?}");
        }
    }
}
