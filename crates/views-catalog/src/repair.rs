// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Safe repairs of the mistakes models make most, for a source that has fully arrived. Each
//! repair keeps what the view means: it takes the view out of the prose or fence around it,
//! renames a tag written as a well-known alias (`VStack` for `Col`), applies the fixes the
//! checks are certain of (a misspelt tag, prop, function or action, bare text), removes a
//! prop no component has and no name is near, closes the tags left open at the end and drops
//! a tag cut off there. A value is never guessed, a misspelt event is never dropped (that
//! would hide that nothing runs), and every repair is reported as a `repaired` diagnostic so
//! a model learns from it. Each step re-reads the source the step before left, so two
//! repairs never conflict.

use views_ir::{Diagnostic, Doc, Fix, Limits, Severity, Span, apply_fixes, markup};

use crate::{check, component, fixes::rename_tag};

/// Tags models write for a component by another name, and the component's tag.
pub const ALIASES: &[(&str, &str)] = &[
    ("A", "Link"),
    ("Alert", "Callout"),
    ("Anchor", "Link"),
    ("B", "Strong"),
    ("Bold", "Strong"),
    ("Btn", "Button"),
    ("Dropdown", "Select"),
    ("HStack", "Row"),
    ("Hr", "Divider"),
    ("I", "Em"),
    ("Img", "Image"),
    ("Input", "TextField"),
    ("Italic", "Em"),
    ("P", "Text"),
    ("Paragraph", "Text"),
    ("Pre", "Code"),
    ("ProgressBar", "Progress"),
    ("Separator", "Divider"),
    ("Textarea", "TextArea"),
    ("VStack", "Col"),
];

/// Diagnostic codes whose fixes are certain and keep the meaning; a fix of a value (a near
/// option for a bad one) is a guess and is left to the author.
const SAFE_FIXES: [&str; 5] = [
    "unknown-component",
    "unknown-prop",
    "unknown-function",
    "bad-action",
    "bare-text",
];

/// A source after [`repair`]. Fields may be added.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Repaired {
    pub source: String,
    /// One `repaired` diagnostic for each repair, in the order they were made.
    pub repairs: Vec<Diagnostic>,
}

/// A repair step: the fixes it makes to a source and its map, noting each.
type Step = fn(&str, &Doc, &mut Vec<Diagnostic>) -> Vec<Fix>;

fn note(message: String, hint: &str) -> Diagnostic {
    Diagnostic::new("repaired", Severity::Info, message).hint(hint)
}

/// Make the safe repairs to `src`, a source that has fully arrived. A source that needs none
/// comes back unchanged with no repairs.
pub fn repair(src: &str) -> Repaired {
    let mut out = Repaired {
        source: src.to_string(),
        repairs: Vec::new(),
    };
    unwrap(&mut out);
    let steps: [Step; 4] = [aliases, certain_fixes, unknown_props, unfinished];
    for step in steps {
        let doc = Doc::parse(&out.source, &Limits::default());
        let fixes = step(&out.source, &doc, &mut out.repairs);
        if !fixes.is_empty() {
            out.source = apply_fixes(&out.source, &fixes);
        }
    }
    out
}

/// The one view in a message of prose or inside a fence; nothing when there is not exactly
/// one view or nothing is around it.
fn unwrap(out: &mut Repaired) {
    let views = markup::views_in(&out.source);
    let [view] = views.as_slice() else { return };
    if view.trim() == out.source.trim() {
        return;
    }
    let fenced =
        out.source.trim_start().starts_with("```") || out.source.trim_start().starts_with("~~~");
    out.repairs.push(note(
        format!(
            "the {} around the view was removed",
            if fenced { "fence" } else { "text" }
        ),
        "send the view alone: start with <View and end with </View>",
    ));
    out.source = view.trim_end().to_string() + "\n";
}

fn aliases(src: &str, doc: &Doc, notes: &mut Vec<Diagnostic>) -> Vec<Fix> {
    let mut out = Vec::new();
    for n in doc.nodes.values() {
        if component(&n.tag).is_some() {
            continue;
        }
        let Some((_, to)) = ALIASES.iter().find(|(from, _)| *from == n.tag) else {
            continue;
        };
        let f = rename_tag(src, n, to);
        if !f.is_empty() {
            notes.push(note(
                format!("<{}> was renamed <{to}>", n.tag),
                &format!("write <{to}>: <{}> is not in the catalog", n.tag),
            ));
            out.extend(f);
        }
    }
    out
}

fn certain_fixes(src: &str, _: &Doc, notes: &mut Vec<Diagnostic>) -> Vec<Fix> {
    let mut out = Vec::new();
    for d in check(src).diagnostics {
        if !SAFE_FIXES.contains(&d.code.as_str()) || d.fixes.is_empty() {
            continue;
        }
        let what = d.hint.clone().unwrap_or_default();
        notes.push(note(format!("{}: fixed ({what})", d.message), &what));
        out.extend(d.fixes);
    }
    out
}

/// Remove each prop that no component has and no name is near, other than an event.
fn unknown_props(src: &str, _: &Doc, notes: &mut Vec<Diagnostic>) -> Vec<Fix> {
    let md = markup::parse(src);
    let mut out = Vec::new();
    for d in check(src).diagnostics {
        if d.code != "unknown-prop" || !d.fixes.is_empty() {
            continue;
        }
        let Some(name) = d.message.split('\'').nth(1) else {
            continue;
        };
        if name.starts_with("on") {
            continue;
        }
        let Some(span) = d.span.and_then(|s| attr_span(&md.nodes, s.start, name)) else {
            continue;
        };
        notes.push(note(
            format!("{}: removed", d.message),
            "use only the props the authoring guide lists",
        ));
        out.push(Fix::new(span, ""));
    }
    out
}

/// The attribute `name` of the element starting at `start`, with the space before it.
fn attr_span(nodes: &[markup::Node], start: usize, name: &str) -> Option<Span> {
    for n in nodes {
        let markup::Node::Element(e) = n else {
            continue;
        };
        if e.span.start == start {
            let a = e.attrs.iter().find(|a| a.name == name)?;
            return Some(Span {
                start: a.span.start.saturating_sub(1),
                end: a.span.end,
            });
        }
        if e.span.start < start && start < e.span.end {
            return attr_span(&e.children, start, name);
        }
    }
    None
}

/// Close the tags left open at the end, and drop a tag cut off there.
fn unfinished(src: &str, _: &Doc, notes: &mut Vec<Diagnostic>) -> Vec<Fix> {
    let md = markup::parse(src);
    let mut out = Vec::new();
    let end = src.len();
    if md.consumed < end && !src[md.consumed..].trim().is_empty() {
        notes.push(note(
            format!(
                "the unfinished '{}' at the end was dropped",
                src[md.consumed..].trim()
            ),
            "finish every tag and formula",
        ));
        out.push(Fix::new(
            Span {
                start: md.consumed,
                end,
            },
            "",
        ));
    }
    let mut open = Vec::new();
    let mut level = md.nodes.as_slice();
    while let Some(markup::Node::Element(e)) = level.last() {
        if e.closed {
            break;
        }
        open.push(e.tag.clone());
        level = &e.children;
    }
    if !open.is_empty() {
        let closers: String = open.iter().rev().map(|t| format!("</{t}>")).collect();
        notes.push(note(
            format!("{closers} was added at the end"),
            "close every tag you open",
        ));
        out.push(Fix::new(Span { start: end, end }, closers + "\n"));
    }
    out
}
