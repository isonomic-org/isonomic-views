// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Checks for drawn content: shapes only inside a `Drawing`, nodes and edges only inside a
//! `Diagram`, written colors, view boxes and path data that can be drawn, and `Math` written
//! in the subset it knows.

use views_ir::{Diagnostic, Doc, Node, Severity};
use views_runtime::{
    draw::{parse_path, view_box},
    math::parse_tex,
};

use crate::{MARKS, tokens};

/// Whether `word` names a color a shape may take.
pub fn is_mark_color(word: &str) -> bool {
    word == "none" || tokens::PALETTE.contains(&word) || tokens::TONES.contains(&word)
}

/// The nearest ancestor of `n` that is not `If`, `Else`, `For` or one of `through`.
fn holder<'a>(doc: &'a Doc, n: &Node, through: &[&str]) -> Option<&'a Node> {
    let mut at = n.parent.and_then(|p| doc.nodes.get(&p));
    while let Some(p) =
        at.filter(|p| matches!(&*p.tag, "If" | "Else" | "For") || through.contains(&p.tag.as_str()))
    {
        at = p.parent.and_then(|p| doc.nodes.get(&p));
    }
    at
}

fn bad(n: &Node, prop: &str, sev: Severity, msg: String, hint: &str) -> Diagnostic {
    Diagnostic::new("bad-value", sev, format!("{prop}: {msg}"))
        .on(n)
        .hint(hint)
}

pub(super) fn check(doc: &Doc, n: &Node, out: &mut Vec<Diagnostic>) {
    let tag = n.tag.as_str();
    if MARKS.contains(&tag) && !holder(doc, n, &["Group"]).is_some_and(|h| h.is("Drawing")) {
        out.push(
            Diagnostic::new(
                "misplaced",
                Severity::Error,
                format!("<{tag}> must be inside a <Drawing>"),
            )
            .on(n)
            .hint("put the shapes in <Drawing viewBox=\"0 0 100 100\" label=\"..\">"),
        );
    }
    if matches!(tag, "Node" | "Edge") && !holder(doc, n, &[]).is_some_and(|h| h.is("Diagram")) {
        out.push(
            Diagnostic::new(
                "misplaced",
                Severity::Error,
                format!("<{tag}> must be inside a <Diagram>"),
            )
            .on(n),
        );
    }
    for prop in ["fill", "stroke", "color"] {
        if (MARKS.contains(&tag))
            && let Some(v) = n.prop(prop)
            && !is_mark_color(v)
        {
            out.push(bad(
                n,
                prop,
                Severity::Error,
                format!("'{v}' is not a palette color or a tone; raw colors are not allowed"),
                "use a palette color such as chart-1 or blue, a tone such as accent, or none",
            ));
        }
    }
    match tag {
        "Drawing" => {
            if let Some(v) = n.prop("viewBox")
                && view_box(v).is_none()
            {
                out.push(bad(
                    n,
                    "viewBox",
                    Severity::Error,
                    format!("'{v}' is not a view box"),
                    "write four numbers, min-x min-y width height, with a width and height above 0",
                ));
            }
        }
        "Path" => {
            if let Some(d) = n.prop("d")
                && let Some(p) = parse_path(d).problem
            {
                out.push(bad(
                    n,
                    "d",
                    Severity::Warning,
                    format!("path data: {p}"),
                    "only the part before it is drawn",
                ));
            }
        }
        "Math" => {
            if let Some(t) = n.prop("tex") {
                for p in parse_tex(t).problems {
                    out.push(bad(
                        n,
                        "tex",
                        Severity::Warning,
                        p,
                        "it is drawn as written; see Math in the guide for what is supported",
                    ));
                }
            }
        }
        "Diagram" => check_diagram(doc, n, out),
        _ => {}
    }
    if matches!(tag, "Rect" | "Circle" | "Path") && n.has("onClick") && !n.has("label") {
        out.push(
            Diagnostic::new(
                "missing-prop",
                Severity::Warning,
                format!("<{tag}> with onClick has no label"),
            )
            .on(n)
            .hint("give it a label: it is the name read out and the text under the pointer"),
        );
    }
}

/// Node ids written as literals are unique, and edges written as literals name them.
fn check_diagram(doc: &Doc, n: &Node, out: &mut Vec<Diagnostic>) {
    let kids: Vec<&Node> = n.children.iter().filter_map(|k| doc.nodes.get(k)).collect();
    let mut ids: Vec<&str> = vec![];
    for k in kids.iter().filter(|k| k.is("Node")) {
        if let Some(id) = k.prop("id") {
            if ids.contains(&id) {
                out.push(bad(
                    k,
                    "id",
                    Severity::Error,
                    format!("two nodes have the id '{id}'"),
                    "give each node its own id",
                ));
            }
            ids.push(id);
        }
    }
    // Only when every node is a literal Node child can an unknown id be told.
    let all_known = !n.has("nodes")
        && kids.iter().all(|k| !k.is("For") && !k.is("If"))
        && kids
            .iter()
            .filter(|k| k.is("Node"))
            .all(|k| k.prop("id").is_some());
    if !all_known {
        return;
    }
    for k in kids.iter().filter(|k| k.is("Edge")) {
        for end in ["from", "to"] {
            if let Some(id) = k.prop(end)
                && !ids.contains(&id)
            {
                out.push(bad(
                    k,
                    end,
                    Severity::Warning,
                    format!("no node has the id '{id}'"),
                    "the edge is not drawn",
                ));
            }
        }
    }
}
