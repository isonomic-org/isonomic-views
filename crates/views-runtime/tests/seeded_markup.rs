// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Seeded rules for the node map (see `seeded/mod.rs` for the seed, the replay and the
//! iteration count):
//!
//! - **stream**: any document, whole or broken, streamed in chunks of random sizes ends in
//!   the same map as parsing it whole, under default and tight limits, and the same IDs
//!   unless a second `key` in a tag rewrites a node's key (the documented exception).
//! - **undo**: random edits that leave the other nodes alone (a new sibling, a changed
//!   literal), then undoing them one by one, give back the map of each step, IDs included;
//!   while an edit stands, every node it did not touch keeps its ID, tag and parent.

mod seeded;

use seeded::{Rng, chunks, corpus, mutate, rule};
use views_ir::{Artifact, Doc, Edit, Limits, Node, NodeId};

const FILE: &str = "seeded_markup";

/// Small limits, so streams cross every one of them.
fn tight() -> Limits {
    Limits::default()
        .with_max_nodes(40)
        .with_max_depth(3)
        .with_max_source(900)
        .with_max_text(12)
}

/// A corpus view, changed by up to three random changes (none half the time).
fn document(rng: &mut Rng, views: &[(String, String)]) -> String {
    let mut src = rng.pick(views).1.clone();
    if rng.one_in(2) {
        for _ in 0..rng.range(1, 3) {
            src = mutate(&src, rng);
        }
    }
    src
}

/// Seeds kept for what they reach: a second `key` written into a tag mid-stream.
const STREAM_SEEDS: &[u64] = &[0x765d_fbb9_8599_faf1];

#[test]
fn stream() {
    let views = corpus();
    rule(FILE, "stream", STREAM_SEEDS, 40, |rng| {
        let src = document(rng, &views);
        let limits = if rng.one_in(4) {
            tight()
        } else {
            Limits::default()
        };
        let mut art = Artifact::create("", limits);
        for chunk in chunks(&src, rng) {
            art.append(chunk);
        }
        let whole = Doc::parse(&src, &limits);
        assert_eq!(
            shape(art.doc()),
            shape(&whole),
            "streamed map; source:\n{src}"
        );
        // The one documented exception to equal IDs: a second `key` in a tag rewrites the
        // node's key while it is written, which gives it a new identity (docs/spec/ir.md).
        let rekeyed = whole
            .diagnostics
            .iter()
            .any(|d| d.code == "duplicate-attribute" && d.message.starts_with("'key'"));
        if !rekeyed {
            assert_eq!(art.doc(), &whole, "streamed IDs; source:\n{src}");
        }
        assert_eq!(&whole, Artifact::create(&src, limits).doc());
    });
}

/// The map without its IDs: each node in document order with its depth, and the diagnostics.
fn shape(doc: &Doc) -> (Vec<String>, String) {
    let nodes = doc
        .preorder()
        .into_iter()
        .map(|id| {
            let n = &doc.nodes[&id];
            let (kind, tag, props, bindings) = (&n.kind, &n.tag, &n.props, &n.bindings);
            let (text, span, done) = (&n.text, &n.span, n.complete);
            let depth = doc.depth(id);
            format!("{depth} {kind:?} {tag} {props:?} {bindings:?} {text:?} {span:?} {done}")
        })
        .collect();
    let diagnostics = doc.diagnostics.iter().map(|d| {
        let at = d.span.as_ref().map(|s| (s.start, s.end));
        format!("{} {} {at:?}", d.code, d.message)
    });
    (nodes, diagnostics.collect::<Vec<_>>().join("\n"))
}

/// The places where a new line with an element can go: the start of a line that opens an
/// element (not the first line, not a closing tag) and that a parse confirms.
fn openings(src: &str) -> Vec<usize> {
    let mut out = Vec::new();
    let mut at = 0;
    for (n, line) in src.split_inclusive('\n').enumerate() {
        let t = line.trim_start();
        if n > 0 && t.starts_with('<') && !t.starts_with("</") && !t.starts_with("<!") {
            out.push(at);
        }
        at += line.len();
    }
    out
}

/// The spans of literal attribute values (`label="..."`, `title="..."`, `placeholder="..."`).
fn literals(src: &str) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    for name in [" label=\"", " title=\"", " placeholder=\""] {
        let mut from = 0;
        while let Some(i) = src[from..].find(name) {
            let start = from + i + name.len();
            match src[start..].find('"') {
                Some(len) => out.push((start, start + len)),
                None => break,
            }
            from = start;
        }
    }
    out
}

/// One edit that leaves the other nodes alone, or `None` if this source has no place for
/// the kind drawn. `n` makes the new text unique.
fn quiet_edit(src: &str, rng: &mut Rng, n: usize) -> Option<String> {
    let mut s = src.to_string();
    if rng.one_in(2) {
        let places = openings(src);
        if places.is_empty() {
            return None;
        }
        let at = *rng.pick(&places);
        let indent: String = src[at..].chars().take_while(|c| *c == ' ').collect();
        s.insert_str(at, &format!("{indent}<Text>probe {n}</Text>\n"));
    } else {
        let spans = literals(src);
        if spans.is_empty() {
            return None;
        }
        let (i, j) = *rng.pick(&spans);
        s.replace_range(i..j, &format!("Changed {n}"));
    }
    Some(s)
}

/// The node of `id` and the tag of its parent, for comparing places.
fn place(doc: &Doc, id: NodeId) -> Option<(String, Option<NodeId>)> {
    doc.node(id).map(|n: &Node| (n.tag.clone(), n.parent))
}

#[test]
fn undo() {
    let views: Vec<_> = corpus()
        .into_iter()
        .filter(|(_, src)| Doc::parse(src, &Limits::default()).diagnostics.is_empty())
        .collect();
    rule(FILE, "undo", &[], 40, |rng| {
        let src = rng.pick(&views).1.clone();
        let mut art = Artifact::create(&src, Limits::default());
        let mut steps = vec![(src.clone(), art.doc().nodes.clone())];
        for n in 0..rng.range(1, 5) {
            let cur = art.source().to_string();
            let Some(next) = quiet_edit(&cur, rng, n) else {
                continue;
            };
            // A new line in the wrong place (inside an expression) is no quiet edit.
            let fresh = Doc::parse(&next, &Limits::default());
            if !fresh.diagnostics.is_empty() {
                continue;
            }
            let before = art.doc().clone();
            if rng.one_in(2) {
                art.replace_source(next.clone());
            } else {
                let (find, with) = one_change(&cur, &next);
                match art.apply_edits(&[Edit::new(find, with)]) {
                    Ok(_) => {}
                    Err(_) => {
                        art.replace_source(next.clone());
                    }
                }
            }
            assert_eq!(art.source(), next);
            for id in before.nodes.keys() {
                let was = place(&before, *id);
                let now = place(art.doc(), *id);
                assert_eq!(now, was, "node {id:?} moved or went; edit {n} of:\n{cur}");
            }
            steps.push((next, art.doc().nodes.clone()));
        }
        while steps.len() > 1 {
            steps.pop();
            let (src, nodes) = steps.last().expect("a step");
            art.replace_source(src.clone());
            assert_eq!(&art.doc().nodes, nodes, "undo to step {}", steps.len() - 1);
        }
    });
}

/// The one changed span of `a` into `b`, widened to a few characters around it, as an
/// edit's find and replace.
fn one_change(a: &str, b: &str) -> (String, String) {
    let start = a.bytes().zip(b.bytes()).take_while(|(x, y)| x == y).count();
    let end = a
        .bytes()
        .rev()
        .zip(b.bytes().rev())
        .take_while(|(x, y)| x == y)
        .count()
        .min(a.len() - start)
        .min(b.len() - start);
    let from = seeded::floor(a, start.saturating_sub(8));
    let (mut ta, mut tb) = (a.len() - end, b.len() - end);
    while !a.is_char_boundary(ta) {
        ta += 1;
    }
    while !b.is_char_boundary(tb) {
        tb += 1;
    }
    (a[from..ta].to_string(), b[from..tb].to_string())
}
