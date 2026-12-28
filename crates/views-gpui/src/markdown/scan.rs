// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The pictures a Markdown body names, read the way the text view reads the body.
//!
//! The scan only decides which names to ask the host for; it is not what keeps a body from
//! fetching, and the body is drawn as written. The text view resolves every picture it draws through the
//! pane, which only ever hands it bytes the host gave, so a picture the scan does not follow
//! fails to load and is never fetched. HTML in a body is shown as text, so it names no
//! picture.

use std::{collections::HashMap, ops::Range};

use markdown::{ParseOptions, mdast::Node};

/// A picture named in a Markdown body.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Picture {
    /// The bytes of the source it is written in.
    pub span: Range<usize>,
    /// The name it gives the picture (its URL in Markdown terms).
    pub name: String,
}

/// The pictures in a Markdown body, in source order. The body is read with the grammar and
/// the options the text view draws it with: math on, and the text between two dollar signs
/// that no math renderer claims read again as prose, as the view does.
pub(crate) fn pictures(src: &str) -> Vec<Picture> {
    let mut options = ParseOptions::gfm();
    options.constructs.math_text = true;
    options.constructs.math_flow = true;
    let Ok(root) = markdown::to_mdast(src, &options) else {
        return Vec::new();
    };
    let mut defs = HashMap::new();
    definitions(&root, &mut defs);
    let mut out = Vec::new();
    walk(src, &root, 0, &defs, &mut out);
    out.sort_by_key(|p| p.span.start);
    out
}

fn definitions(node: &Node, defs: &mut HashMap<String, String>) {
    if let Node::Definition(d) = node {
        defs.entry(d.identifier.clone())
            .or_insert_with(|| d.url.clone());
    }
    for child in node.children().into_iter().flatten() {
        definitions(child, defs);
    }
}

/// Visit `node`, whose positions are counted from byte `at` of `src`.
fn walk(src: &str, node: &Node, at: usize, defs: &HashMap<String, String>, out: &mut Vec<Picture>) {
    let span = node
        .position()
        .map(|p| at + p.start.offset..at + p.end.offset)
        .filter(|r| r.start <= r.end && src.get(r.clone()).is_some());
    match (node, span) {
        (Node::Image(i), Some(span)) => out.push(Picture {
            span,
            name: i.url.clone(),
        }),
        (Node::ImageReference(r), Some(span)) => {
            if let Some(name) = defs.get(&r.identifier) {
                out.push(Picture {
                    span,
                    name: name.clone(),
                });
            }
        }
        (Node::InlineMath(_), Some(span)) => {
            for child in prose(&src[span.clone()]) {
                walk(src, &child, span.start, defs, out);
            }
        }
        _ => {}
    }
    for child in node.children().into_iter().flatten() {
        walk(src, child, at, defs, out);
    }
}

/// The passes [`html_as_text`] makes at most.
const PASSES: usize = 4;

/// The body with its HTML made text: within each piece of raw HTML, block or inline, every
/// `<`, `&` and `\` is escaped with a backslash, so the text view reads each tag as the text it
/// is written as and draws no element of it. The body is read as [`pictures`] reads it (math
/// prose included), and again until no HTML is left, at most a few times.
pub(crate) fn html_as_text(src: &str) -> String {
    let mut out = src.to_string();
    for _ in 0..PASSES {
        let mut spans = html_spans(&out);
        if spans.is_empty() {
            break;
        }
        spans.sort_by_key(|r| r.start);
        let mut next = String::with_capacity(out.len() + 16);
        let mut last = 0;
        for span in spans {
            if span.start < last {
                continue;
            }
            next.push_str(&out[last..span.start]);
            for c in out[span.clone()].chars() {
                if matches!(c, '<' | '&' | '\\') {
                    next.push('\\');
                }
                next.push(c);
            }
            last = span.end;
        }
        next.push_str(&out[last..]);
        out = next;
    }
    out
}

/// The bytes of each piece of raw HTML in a body.
fn html_spans(src: &str) -> Vec<Range<usize>> {
    let mut options = ParseOptions::gfm();
    options.constructs.math_text = true;
    options.constructs.math_flow = true;
    let Ok(root) = markdown::to_mdast(src, &options) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    html_in(src, &root, 0, &mut out);
    out
}

fn html_in(src: &str, node: &Node, at: usize, out: &mut Vec<Range<usize>>) {
    let span = node
        .position()
        .map(|p| at + p.start.offset..at + p.end.offset)
        .filter(|r| r.start <= r.end && src.get(r.clone()).is_some());
    match (node, span) {
        (Node::Html(_), Some(span)) => out.push(span),
        (Node::InlineMath(_), Some(span)) => {
            for child in prose(&src[span.clone()]) {
                html_in(src, &child, span.start, out);
            }
        }
        _ => {}
    }
    for child in node.children().into_iter().flatten() {
        html_in(src, child, at, out);
    }
}

/// The text between two dollar signs read again as prose, as the text view reads math no
/// renderer claims: the nodes of its one paragraph, counted from the first dollar sign.
/// Nothing when it holds no markup.
fn prose(literal: &str) -> Vec<Node> {
    let markup = literal.bytes().any(|b| b"<*_[`~\\!&".contains(&b))
        || literal.contains("://")
        || literal.contains("www.");
    if !markup {
        return Vec::new();
    }
    let options = ParseOptions::gfm();
    let Ok(Node::Root(root)) = markdown::to_mdast(literal, &options) else {
        return Vec::new();
    };
    match <[Node; 1]>::try_from(root.children) {
        Ok([Node::Paragraph(p)]) => p.children,
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests;
