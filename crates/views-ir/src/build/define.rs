// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Templates. `<Define name="Metric" params="label value">…</Define>`, written directly inside
//! the root, declares a template; `<Metric label="Users" value={data.users} />` after it uses
//! it. The builder puts the template's content in place of each use, with every free name
//! that is a parameter replaced by the formula given at the use (in brackets, so it reads as
//! one value), so everything after the builder sees ordinary nodes. `<Children />` in a
//! template stands for the children the use was given. A template that uses itself, directly
//! or through another, is never expanded. A use before its `Define` is an ordinary element.

use crate::markup::{AttrValue, Element, Node};
use crate::{Diagnostic, Severity, Span};

pub(crate) const DEFINE: &str = "Define";
/// Where a template puts the children of a use.
pub(crate) const CHILDREN: &str = "Children";
/// Props a use may carry that are not parameters: they go to the template's single root.
const PASSED: [&str; 2] = ["key", "class"];
/// Names a parameter should not take: inside the template they would mean the parameter.
const RESERVED: [&str; 7] = [
    "local", "shared", "data", "request", "event", "form", "host",
];

pub(crate) struct Def<'a> {
    name: String,
    params: Vec<String>,
    el: &'a Element,
    recursive: bool,
}

/// The templates a root defines, in order.
#[derive(Default)]
pub(crate) struct Defs<'a> {
    list: Vec<Def<'a>>,
}

impl Defs<'_> {
    pub(crate) const EMPTY: Defs<'static> = Defs { list: Vec::new() };
}

/// The diagnostic for a `Define` that is not directly inside the root.
pub(crate) fn misplaced(e: &Element) -> Diagnostic {
    diag(
        Diagnostic::new(
            "define-name",
            Severity::Warning,
            "<Define> belongs directly inside <View>; this one defines nothing",
        ),
        e.name_span.into(),
        "move it to the top of the view",
    )
}

fn diag(d: Diagnostic, span: Span, hint: &str) -> Diagnostic {
    d.at(span).hint(hint)
}

fn str_attr<'e>(e: &'e Element, name: &str) -> Option<&'e str> {
    match &e.attr(name)?.value {
        AttrValue::Str(s) => Some(s.as_str()),
        _ => None,
    }
}

fn is_tag_name(s: &str) -> bool {
    s.chars().next().is_some_and(|c| c.is_ascii_uppercase())
        && s.chars().all(|c| c.is_ascii_alphanumeric())
}

fn is_param_name(s: &str) -> bool {
    s.chars()
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

impl<'a> Defs<'a> {
    /// The `Define` children of `root` that make a template, with the diagnostics for those
    /// that do not and for parameters that hide a scope.
    pub(crate) fn of(root: &'a Element, diags: &mut Vec<Diagnostic>) -> Defs<'a> {
        let mut defs = Defs::default();
        for c in &root.children {
            let Node::Element(e) = c else { continue };
            if e.tag != DEFINE || !e.closed {
                continue;
            }
            let span: Span = e.name_span.into();
            let name = str_attr(e, "name").unwrap_or("");
            if !is_tag_name(name) || matches!(name, DEFINE | CHILDREN | "View") {
                diags.push(diag(
                    Diagnostic::new(
                        "define-name",
                        Severity::Error,
                        format!("<Define> needs a name like Metric, not '{name}'"),
                    ),
                    span,
                    "give name=\"Metric\": a capital letter, then letters and digits",
                ));
                continue;
            }
            if defs.list.iter().any(|d| d.name == name) {
                diags.push(diag(
                    Diagnostic::new(
                        "define-name",
                        Severity::Warning,
                        format!("<{name}> is defined twice; the first one is used"),
                    ),
                    span,
                    "give each template its own name",
                ));
                continue;
            }
            let params: Vec<String> = str_attr(e, "params")
                .unwrap_or("")
                .split_whitespace()
                .filter(|p| is_param_name(p))
                .map(str::to_string)
                .collect();
            for p in params.iter().filter(|p| RESERVED.contains(&p.as_str())) {
                diags.push(diag(
                    Diagnostic::new(
                        "shadowed-name",
                        Severity::Warning,
                        format!("parameter {p} hides {p} inside <{name}>"),
                    ),
                    span,
                    "choose another name, such as amount",
                ));
            }
            defs.list.push(Def {
                name: name.to_string(),
                params,
                el: e,
                recursive: false,
            });
        }
        defs.mark_recursive(diags);
        defs
    }

    /// Mark each template that reaches itself through the templates its content uses.
    fn mark_recursive(&mut self, diags: &mut Vec<Diagnostic>) {
        let uses: Vec<Vec<usize>> = (self.list.iter())
            .map(|d| {
                let mut tags = Vec::new();
                tags_in(&d.el.children, &mut tags);
                (self.list.iter().enumerate())
                    .filter(|(_, o)| tags.contains(&o.name.as_str()))
                    .map(|(i, _)| i)
                    .collect()
            })
            .collect();
        for i in 0..self.list.len() {
            let (mut seen, mut todo) = (vec![false; uses.len()], uses[i].clone());
            while let Some(j) = todo.pop() {
                if j == i {
                    self.list[i].recursive = true;
                    break;
                }
                if !std::mem::replace(&mut seen[j], true) {
                    todo.extend(&uses[j]);
                }
            }
            if self.list[i].recursive {
                let d = &self.list[i];
                diags.push(diag(
                    Diagnostic::new(
                        "define-recursive",
                        Severity::Error,
                        format!("<{}> uses itself, so it is never expanded", d.name),
                    ),
                    d.el.name_span.into(),
                    "a template may use other templates, but not itself",
                ));
            }
        }
    }

    /// The template `e` uses, if one by its name is defined before `at`.
    pub(crate) fn find(&self, e: &Element, at: usize) -> Option<&Def<'a>> {
        (self.list.iter()).find(|d| d.name == e.tag && d.el.span.end <= at)
    }
}

fn tags_in<'n>(nodes: &'n [Node], out: &mut Vec<&'n str>) {
    for n in nodes {
        if let Node::Element(e) = n {
            out.push(&e.tag);
            tags_in(&e.children, out);
        }
    }
}

impl Def<'_> {
    /// What the use `u` stands for: the template's content with the parameters put in, or
    /// nothing when the template uses itself. Attributes that are not parameters are
    /// reported.
    pub(crate) fn expand(&self, u: &Element, diags: &mut Vec<Diagnostic>) -> Vec<Node> {
        if self.recursive {
            return vec![];
        }
        let mut args: Vec<(String, String)> = Vec::new();
        for a in &u.attrs {
            if !self.params.contains(&a.name) {
                if !PASSED.contains(&a.name.as_str()) {
                    diags.push(diag(
                        Diagnostic::new(
                            "define-param",
                            Severity::Warning,
                            format!("<{}> has no parameter {}; it is ignored", self.name, a.name),
                        ),
                        a.span.into(),
                        &format!("its parameters are: {}", self.params.join(" ")),
                    ));
                }
                continue;
            }
            let v = match &a.value {
                AttrValue::Str(s) => serde_json::to_string(s).unwrap_or_default(),
                AttrValue::Expr(s) if s.trim().is_empty() => "null".into(),
                AttrValue::Expr(s) => format!("({s})"),
                _ => "true".into(),
            };
            args.push((a.name.clone(), v));
        }
        // A parameter not given is null.
        let with = |name: &str| {
            (self.params.iter().any(|p| p == name)).then(|| {
                (args.iter().find(|(n, _)| n == name)).map_or("null".into(), |(_, v)| v.clone())
            })
        };
        let mut out: Vec<Node> = self.el.children.iter().map(|n| put(n, &with, u)).collect();
        pass_on(&mut out, u);
        flatten(out)
    }
}

/// `n` with the parameters put into its formulas and each `<Children />` holding the children
/// of the use, to be flattened in place.
fn put(n: &Node, with: &dyn Fn(&str) -> Option<String>, u: &Element) -> Node {
    let rename = |s: &str| views_expr::rename_free(s, with).unwrap_or_else(|| s.to_string());
    match n {
        Node::Element(e) if e.tag == CHILDREN => {
            let mut holder = e.clone();
            holder.children = u.children.clone();
            holder.tag = CHILDREN.into();
            Node::Element(holder)
        }
        Node::Element(e) => {
            let mut e = e.clone();
            // While the use is still being written, so is what it stands for.
            e.closed &= u.closed;
            for a in &mut e.attrs {
                if let AttrValue::Expr(s) = &a.value {
                    a.value = AttrValue::Expr(rename(s));
                }
            }
            e.children = e.children.iter().map(|c| put(c, with, u)).collect();
            Node::Element(e)
        }
        Node::Expr(x) => {
            let mut x = x.clone();
            x.src = rename(&x.src);
            Node::Expr(x)
        }
        other => other.clone(),
    }
}

/// The use's key and class, given to the template's root when the template has one element
/// and nothing else but blank text.
fn pass_on(out: &mut [Node], u: &Element) {
    let mut roots = out.iter_mut().filter(|n| match n {
        Node::Text(t) => !t.text.trim().is_empty(),
        _ => true,
    });
    let (Some(Node::Element(root)), None) = (roots.next(), roots.next()) else {
        return;
    };
    for name in PASSED {
        let Some(a) = u.attr(name) else { continue };
        match root.attrs.iter_mut().find(|r| r.name == name) {
            Some(r) if name == "class" => {
                if let (AttrValue::Str(mine), AttrValue::Str(theirs)) = (&mut r.value, &a.value) {
                    *mine = format!("{mine} {theirs}");
                }
            }
            Some(r) => r.value = a.value.clone(),
            None => root.attrs.push(a.clone()),
        }
    }
}

/// `nodes` with every `<Children />` holder replaced by what it holds.
fn flatten(nodes: Vec<Node>) -> Vec<Node> {
    let mut out = Vec::with_capacity(nodes.len());
    for n in nodes {
        match n {
            Node::Element(e) if e.tag == CHILDREN => out.extend(e.children),
            Node::Element(mut e) => {
                e.children = flatten(std::mem::take(&mut e.children));
                out.push(Node::Element(e));
            }
            other => out.push(other),
        }
    }
    out
}
