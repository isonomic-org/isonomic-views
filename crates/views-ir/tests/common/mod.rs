// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Helpers shared by the edit tests.

#![allow(dead_code)]

use std::collections::{BTreeMap, BTreeSet};

use views_ir::{Artifact, Doc, Edit, Kind, Limits, Node, NodeId};

pub fn lim() -> Limits {
    Limits::default()
}

pub fn edit(find: &str, replace: &str) -> Edit {
    Edit {
        find: find.into(),
        replace: replace.into(),
    }
}

pub struct Rng(pub u64);

impl Rng {
    pub fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n.max(1) as u64) as usize
    }
}

/// Everything about an artifact that a failed edit must leave alone.
pub fn state(a: &Artifact) -> (String, Doc, u64, u64) {
    (
        a.source().to_string(),
        a.doc().clone(),
        a.version(),
        a.full_reparses(),
    )
}

/// The map without IDs: each node in document order with its depth and content.
pub fn shape(d: &Doc) -> Vec<(usize, Kind, String, String, String, String, bool)> {
    d.preorder()
        .into_iter()
        .map(|id| {
            let n = &d.nodes[&id];
            (
                d.depth(id),
                n.kind,
                n.tag.clone(),
                format!("{:?}{:?}", n.props, n.bindings),
                n.text.clone(),
                format!("{:?}", n.span),
                n.complete,
            )
        })
        .collect()
}

/// Parent and child links agree, every node is reachable, and no ID is at or past `next_id`.
pub fn assert_well_formed(d: &Doc, what: &str) {
    let reachable: BTreeSet<NodeId> = d.preorder().into_iter().collect();
    assert_eq!(reachable.len(), d.nodes.len(), "unreachable nodes: {what}");
    for (id, n) in &d.nodes {
        assert_eq!(*id, n.id, "{what}");
        assert!(n.id < d.next_id, "{what}");
        for c in &n.children {
            assert_eq!(d.nodes[c].parent, Some(*id), "{what}");
        }
    }
    if let Some(r) = d.root_node() {
        assert_eq!(r.parent, None, "{what}");
    }
}

pub fn by_prop<'a>(d: &'a Doc, name: &str, value: &str) -> &'a Node {
    d.nodes
        .values()
        .find(|n| n.prop(name) == Some(value))
        .unwrap_or_else(|| panic!("no node with {name}={value}"))
}

/// A nested view whose elements each carry a unique `n` and an editable `t`.
pub fn labelled(rng: &mut Rng, count: usize) -> String {
    fn el(rng: &mut Rng, next: &mut usize, count: usize, depth: usize, out: &mut String) {
        let n = *next;
        *next += 1;
        let tag = ["Col", "Row", "Card", "Text"][rng.below(4)];
        out.push_str(&format!("<{tag} n=\"{n}\" t=\"v{n}a\">"));
        if tag == "Text" {
            out.push_str("same words");
        } else {
            while *next < count && depth < 5 && rng.below(4) != 0 {
                el(rng, next, count, depth + 1, out);
            }
        }
        out.push_str(&format!("</{tag}>"));
    }
    let mut out = String::from("<View n=\"0\" t=\"v0a\">");
    let mut next = 1;
    while next < count {
        el(rng, &mut next, count, 1, &mut out);
    }
    out.push_str("</View>");
    out
}

pub fn ids_by_label(d: &Doc) -> BTreeMap<String, NodeId> {
    d.nodes
        .values()
        .filter_map(|n| n.prop("n").map(|l| (l.to_string(), n.id)))
        .collect()
}
