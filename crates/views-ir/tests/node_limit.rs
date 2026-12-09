// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The node limit: the first nodes in document order are kept, the cut is reported once, and
//! a stream past the limit never brings dropped content back.

use views_ir::{Artifact, Doc, Limits};

fn lim(max_nodes: usize) -> Limits {
    Limits {
        max_nodes,
        ..Limits::default()
    }
}

fn node_limits(d: &Doc) -> usize {
    d.diagnostics
        .iter()
        .filter(|x| x.code == "limit-nodes")
        .count()
}

#[test]
fn a_view_past_the_default_limit_keeps_the_first_nodes_and_says_so_once() {
    let rows = (0..2_100)
        .map(|i| format!("<Text>{i}</Text>"))
        .collect::<String>();
    let src = format!("<View>{rows}</View>");
    let d = Doc::parse(&src, &Limits::default());
    assert_eq!(d.len(), Limits::default().max_nodes);
    assert_eq!(node_limits(&d), 1);
    // The kept nodes are the first ones: the last text kept is an early row.
    let texts: Vec<&str> = d
        .preorder()
        .into_iter()
        .filter_map(|id| d.nodes.get(&id))
        .filter(|n| !n.text.is_empty())
        .map(|n| n.text.as_str())
        .collect();
    assert_eq!(texts.first(), Some(&"0"));
    assert!(!texts.contains(&"2099"));
}

#[test]
fn streamed_and_built_maps_agree_on_one_node_limit_diagnostic() {
    let src = format!("<View>{}</View>", "<Text>x</Text>".repeat(50));
    let lim = lim(20);
    let built = Doc::parse(&src, &lim);
    assert_eq!(node_limits(&built), 1);
    let mut art = Artifact::create("", lim);
    let mut len = 0;
    for (i, chunk) in src.as_bytes().chunks(5).enumerate() {
        art.append(std::str::from_utf8(chunk).expect("ascii"));
        assert!(node_limits(art.doc()) <= 1, "chunk {i}");
        // Past the limit, no chunk brings a node back.
        assert!(art.doc().len() >= len && art.doc().len() <= 20, "chunk {i}");
        len = art.doc().len();
    }
    assert_eq!(art.doc().diagnostics, built.diagnostics);
    assert_eq!(art.doc().len(), built.len());
}
