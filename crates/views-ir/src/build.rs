// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Lowering markup to a node map, keeping IDs from the previous map.

use std::{
    collections::{BTreeMap, HashMap, hash_map::DefaultHasher},
    hash::{Hash, Hasher},
};

use crate::{Diagnostic, Doc, Kind, Limits, Node, NodeId, Severity, Span, markup};

mod align;
mod define;
use align::align;
use define::{CHILDREN, DEFINE, Defs};

/// A lowered node before IDs are assigned.
pub(crate) struct Tmp {
    pub kind: Kind,
    pub tag: String,
    pub key: Option<String>,
    pub props: BTreeMap<String, String>,
    pub bindings: BTreeMap<String, String>,
    pub text: String,
    pub span: Span,
    pub complete: bool,
    pub children: Vec<Tmp>,
    pub fp: u64,
}

/// How much of the source is read, and the diagnostic when that is not all of it.
pub(crate) fn source_cut(src: &str, limits: &Limits) -> (usize, Option<Diagnostic>) {
    let mut cut = src.len().min(limits.max_source);
    while !src.is_char_boundary(cut) {
        cut -= 1;
    }
    let diag = (cut < src.len()).then(|| {
        Diagnostic::new(
            "limit-source",
            Severity::Error,
            format!(
                "source is longer than {} bytes; the rest is ignored",
                limits.max_source
            ),
        )
        .at(Span {
            start: cut,
            end: src.len(),
        })
    });
    (cut, diag)
}

pub(crate) fn from_markup(d: &markup::Diagnostic) -> Diagnostic {
    Diagnostic::new(d.code, d.severity.into(), d.message.clone()).at(d.span.into())
}

/// The diagnostic for a top-level node that is not the root.
pub(crate) fn outside_root(n: &markup::Node) -> Diagnostic {
    match n {
        markup::Node::Element(e) => outside_root_el(e),
        other => Diagnostic::new(
            "outside-root",
            Severity::Warning,
            "content outside the root element is ignored",
        )
        .at(other.span().into()),
    }
}

pub(crate) fn outside_root_el(e: &markup::Element) -> Diagnostic {
    Diagnostic::new(
        "extra-root",
        Severity::Warning,
        format!("<{}> is outside the root element and is ignored", e.tag),
    )
    .at(e.span.into())
}

pub fn build(src: &str, prev: Option<&Doc>, limits: &Limits) -> Doc {
    let (cut, cut_diag) = source_cut(src, limits);
    let mut diagnostics: Vec<Diagnostic> = cut_diag.into_iter().collect();
    let md = markup::parse(&src[..cut]);
    diagnostics.extend(md.diagnostics.iter().map(from_markup));

    let mut budget = limits.max_nodes;
    let mut root_el = None;
    for n in &md.nodes {
        match n {
            markup::Node::Element(e) if root_el.is_none() => root_el = Some(e),
            other => diagnostics.push(outside_root(other)),
        }
    }
    let root_tmp = root_el.map(|e| {
        let defs = Defs::of(e, &mut diagnostics);
        let cx = Cx {
            defs: &defs,
            at: None,
        };
        lower_el_in(e, 0, limits, &mut budget, &mut diagnostics, &cx)
    });
    node_limit_once(&mut diagnostics);

    let mut doc = Doc {
        root: None,
        nodes: BTreeMap::new(),
        next_id: prev.map_or(1, |p| p.next_id),
        diagnostics,
    };
    if let Some(t) = root_tmp.flatten() {
        let old_root = prev
            .and_then(|p| p.root_node())
            .filter(|r| r.kind == t.kind && r.tag == t.tag);
        let id = insert(&mut doc, prev, t, old_root.map(|r| r.id), None);
        doc.root = Some(id);
    }
    doc
}

/// Keep the first `limit-nodes` diagnostic only: the node limit is crossed once, however
/// many nodes it drops.
pub(crate) fn node_limit_once(diags: &mut Vec<Diagnostic>) {
    let mut seen = false;
    diags.retain(|d| {
        if d.code != "limit-nodes" {
            return true;
        }
        !std::mem::replace(&mut seen, true)
    });
}

/// The diagnostic for a node dropped because the node budget is spent.
pub(crate) fn over_budget(limits: &Limits, span: markup::Span) -> Diagnostic {
    Diagnostic::new(
        "limit-nodes",
        Severity::Error,
        format!("more than {} nodes; the rest are dropped", limits.max_nodes),
    )
    .at(span.into())
}

/// The diagnostic for an element whose children are dropped because it is nested too deeply.
pub(crate) fn too_deep(limits: &Limits, e: &markup::Element) -> Diagnostic {
    Diagnostic::new(
        "limit-depth",
        Severity::Error,
        format!("nesting deeper than {} is dropped", limits.max_depth),
    )
    .at(e.name_span.into())
}

/// Markup the parser gives that this builder does not know.
fn unknown_markup(what: &str, span: markup::Span) -> Diagnostic {
    Diagnostic::new(
        "unknown-markup",
        Severity::Warning,
        format!("{what} this engine does not read; it is ignored"),
    )
    .at(span.into())
}

fn clip(s: &str, limits: &Limits, diags: &mut Vec<Diagnostic>, span: markup::Span) -> String {
    if s.len() <= limits.max_text {
        return s.to_string();
    }
    diags.push(
        Diagnostic::new(
            "limit-text",
            Severity::Error,
            format!("text longer than {} bytes is cut", limits.max_text),
        )
        .at(span.into()),
    );
    let mut c = limits.max_text;
    while !s.is_char_boundary(c) {
        c -= 1;
    }
    s[..c].to_string()
}

pub(crate) type Attrs = (BTreeMap<String, String>, BTreeMap<String, String>);

/// An element's literal props and bindings, with diagnostics for values that are too long.
pub(crate) fn head(e: &markup::Element, limits: &Limits, diags: &mut Vec<Diagnostic>) -> Attrs {
    let mut props = BTreeMap::new();
    let mut bindings = BTreeMap::new();
    for a in &e.attrs {
        match &a.value {
            markup::AttrValue::Str(s) => {
                props.insert(a.name.clone(), clip(s, limits, diags, a.span));
            }
            markup::AttrValue::Flag => {
                props.insert(a.name.clone(), "true".into());
            }
            markup::AttrValue::Expr(s) => {
                bindings.insert(a.name.clone(), clip(s, limits, diags, a.span));
            }
            // A form of attribute added to the parser later: reported, not read.
            _ => diags.push(unknown_markup("an attribute written in a form", a.span)),
        }
    }
    (props, bindings)
}

/// The templates in reach while lowering, and the position of the use being expanded, if
/// any: inside a template, every template the root defines before that use is in reach.
pub(crate) struct Cx<'d, 'a> {
    defs: &'d Defs<'a>,
    at: Option<usize>,
}

const NO_TEMPLATES: Cx<'static, 'static> = Cx {
    defs: &Defs::EMPTY,
    at: None,
};

pub(crate) fn lower_el(
    e: &markup::Element,
    depth: usize,
    limits: &Limits,
    budget: &mut usize,
    diags: &mut Vec<Diagnostic>,
) -> Option<Tmp> {
    lower_el_in(e, depth, limits, budget, diags, &NO_TEMPLATES)
}

fn lower_el_in(
    e: &markup::Element,
    depth: usize,
    limits: &Limits,
    budget: &mut usize,
    diags: &mut Vec<Diagnostic>,
    cx: &Cx,
) -> Option<Tmp> {
    if *budget == 0 {
        diags.push(over_budget(limits, e.span));
        return None;
    }
    *budget -= 1;
    let (props, bindings) = head(e, limits, diags);
    let key = props.get("key").or(bindings.get("key")).cloned();
    let mut children = Vec::new();
    if depth >= limits.max_depth && !e.children.is_empty() {
        diags.push(too_deep(limits, e));
    } else {
        for c in &e.children {
            lower_child(c, depth + 1, limits, budget, diags, cx, &mut children);
        }
    }
    Some(finish(Tmp {
        kind: Kind::Element,
        tag: e.tag.clone(),
        key,
        props,
        bindings,
        text: String::new(),
        span: e.span.into(),
        complete: e.closed,
        children,
        fp: 0,
    }))
}

/// Lower the child `c` into `out`: a `Define` without its content, a use of a template as the
/// template's content, anything else as itself.
fn lower_child(
    c: &markup::Node,
    depth: usize,
    limits: &Limits,
    budget: &mut usize,
    diags: &mut Vec<Diagnostic>,
    cx: &Cx,
    out: &mut Vec<Tmp>,
) {
    let markup::Node::Element(e) = c else {
        out.extend(lower_in(c, depth, limits, budget, diags, cx));
        return;
    };
    if e.tag == DEFINE {
        if depth != 1 {
            diags.push(define::misplaced(e));
        }
        let mut head = e.clone();
        head.children.clear();
        out.extend(lower_el_in(&head, depth, limits, budget, diags, cx));
        return;
    }
    let at = cx.at.unwrap_or(e.span.start);
    let Some(def) = cx.defs.find(e, at).filter(|_| e.tag != CHILDREN) else {
        out.extend(lower_el_in(e, depth, limits, budget, diags, cx));
        return;
    };
    // Each expansion spends a node, so a chain of templates that doubles itself stops at the
    // budget instead of growing without bound.
    if *budget == 0 {
        diags.push(over_budget(limits, e.span));
        return;
    }
    *budget -= 1;
    let inner = Cx {
        defs: cx.defs,
        at: Some(at),
    };
    for n in def.expand(e, diags) {
        lower_child(&n, depth, limits, budget, diags, &inner, out);
    }
}

pub(crate) fn lower(
    n: &markup::Node,
    depth: usize,
    limits: &Limits,
    budget: &mut usize,
    diags: &mut Vec<Diagnostic>,
) -> Option<Tmp> {
    lower_in(n, depth, limits, budget, diags, &NO_TEMPLATES)
}

fn lower_in(
    n: &markup::Node,
    depth: usize,
    limits: &Limits,
    budget: &mut usize,
    diags: &mut Vec<Diagnostic>,
    cx: &Cx,
) -> Option<Tmp> {
    let leaf = |budget: &mut usize, diags: &mut Vec<Diagnostic>, kind, tag: &str| {
        if *budget == 0 {
            diags.push(over_budget(limits, n.span()));
            return None;
        }
        *budget -= 1;
        Some(Tmp {
            kind,
            tag: tag.into(),
            key: None,
            props: BTreeMap::new(),
            bindings: BTreeMap::new(),
            text: String::new(),
            span: n.span().into(),
            complete: true,
            children: vec![],
            fp: 0,
        })
    };
    let t = match n {
        markup::Node::Element(e) => return lower_el_in(e, depth, limits, budget, diags, cx),
        markup::Node::Text(x) => {
            let mut t = leaf(budget, diags, Kind::Text, "#text")?;
            t.text = clip(&x.text, limits, diags, x.span);
            t.complete = x.complete;
            t
        }
        markup::Node::Expr(x) => {
            let mut t = leaf(budget, diags, Kind::Expr, "#expr")?;
            let src = clip(&x.src, limits, diags, x.span);
            t.bindings.insert("value".into(), src);
            t
        }
        // A kind of node added to the parser later: reported, not lowered.
        _ => {
            diags.push(unknown_markup("a node of a kind", n.span()));
            return None;
        }
    };
    Some(finish(t))
}

fn finish(mut t: Tmp) -> Tmp {
    t.fp = {
        let mut h = DefaultHasher::new();
        (t.kind, &t.tag, &t.props, &t.bindings, &t.text).hash(&mut h);
        for c in &t.children {
            c.fp.hash(&mut h);
        }
        h.finish()
    };
    t
}

/// Content fingerprint of a node subtree in a map; equal to the fingerprint the builder
/// computes for the same content.
pub fn fingerprint(doc: &Doc, id: NodeId) -> u64 {
    let mut memo = HashMap::new();
    fp_of(doc, id, &mut memo)
}

fn fp_of(doc: &Doc, id: NodeId, memo: &mut HashMap<NodeId, u64>) -> u64 {
    if let Some(f) = memo.get(&id) {
        return *f;
    }
    let Some(n) = doc.nodes.get(&id) else {
        return 0;
    };
    let mut h = DefaultHasher::new();
    (n.kind, &n.tag, &n.props, &n.bindings, &n.text).hash(&mut h);
    for c in &n.children {
        fp_of(doc, *c, memo).hash(&mut h);
    }
    let f = h.finish();
    memo.insert(id, f);
    f
}

fn insert(
    doc: &mut Doc,
    prev: Option<&Doc>,
    t: Tmp,
    reuse: Option<NodeId>,
    parent: Option<NodeId>,
) -> NodeId {
    let id = reuse.unwrap_or_else(|| {
        let id = doc.next_id;
        doc.next_id += 1;
        id
    });
    let old_children: Vec<&Node> = match (prev, reuse) {
        (Some(p), Some(r)) => p.nodes.get(&r).map_or(vec![], |n| {
            n.children.iter().filter_map(|c| p.nodes.get(c)).collect()
        }),
        _ => vec![],
    };
    let matches = align(prev, &old_children, &t.children);
    let mut kids = Vec::with_capacity(t.children.len());
    let tmp_children = t.children;
    let node = Node {
        id,
        kind: t.kind,
        tag: t.tag,
        props: t.props,
        bindings: t.bindings,
        text: t.text,
        children: vec![],
        parent,
        span: t.span,
        complete: t.complete,
    };
    doc.nodes.insert(id, node);
    for (c, m) in tmp_children.into_iter().zip(matches) {
        kids.push(insert(doc, prev, c, m, Some(id)));
    }
    if let Some(n) = doc.nodes.get_mut(&id) {
        n.children = kids;
    }
    id
}
