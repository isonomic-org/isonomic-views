// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `If` and `Else` chains: which branch shows.

use std::rc::Rc;

use views_ir::{Doc, Limits};
use views_runtime::{Chain, DenyAll, Frame, MemoryStore, Runtime};

/// The texts of the branches that show among the root's children, in order.
fn shown(n: i32, body: &str) -> Vec<String> {
    let src = format!(r#"<View local={{{{ n: {n} }}}}>{body}</View>"#);
    let rt = Runtime::new(
        Doc::parse(&src, &Limits::default()),
        Rc::new(DenyAll),
        MemoryStore::handle(),
        Limits::default(),
    );
    let doc = rt.doc();
    let root = doc.root_node().expect("root");
    let frame = Frame::root();
    let mut chain = Chain::default();
    let mut out = vec![];
    for id in &root.children {
        if rt.branch(*id, &frame, &mut chain) == Some(true) {
            let kid = doc.nodes[id].children.first();
            out.push(kid.map(|k| rt.text(*k, &frame)).unwrap_or_default());
        }
    }
    out
}

const CHAIN: &str = r#"<If when={local.n == 0}><Text>none</Text></If>
<Else when={local.n == 1}><Text>one</Text></Else>
<Else when={local.n == 2}><Text>two</Text></Else>
<Else><Text>many</Text></Else>"#;

#[test]
fn exactly_one_branch_of_a_chain_shows() {
    assert_eq!(shown(0, CHAIN), ["none"]);
    assert_eq!(shown(1, CHAIN), ["one"]);
    assert_eq!(shown(2, CHAIN), ["two"]);
    assert_eq!(shown(7, CHAIN), ["many"]);
}

#[test]
fn a_chain_ends_at_any_other_element_and_after_a_plain_else() {
    let broken =
        r#"<If when={false}><Text>a</Text></If><Text>between</Text><Else><Text>b</Text></Else>"#;
    assert!(shown(0, broken).is_empty());
    let twice = r#"<If when={false}><Text>a</Text></If><Else><Text>b</Text></Else><Else><Text>c</Text></Else>"#;
    assert_eq!(shown(0, twice), ["b"]);
    let alone = r#"<Else><Text>a</Text></Else>"#;
    assert!(shown(0, alone).is_empty());
    // Two chains side by side are separate.
    let two = r#"<If when={true}><Text>a</Text></If><If when={false}><Text>b</Text></If><Else><Text>c</Text></Else>"#;
    assert_eq!(shown(0, two), ["a", "c"]);
}

#[test]
fn every_prefix_of_a_chain_shows_at_most_one_branch() {
    for n in 0..4 {
        for cut in 1..CHAIN.len() {
            let got = shown(n, &CHAIN[..cut]);
            assert!(got.len() <= 1, "{n} {cut}: {got:?}");
        }
    }
}
