// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! What checking a view returns: diagnostics that wait for a node to finish streaming, and
//! one mistake repeated reported once with a count.

use serde::Serialize;
use views_ir::{Artifact, Diagnostic, Doc, Limits, NodeId, Severity, cap};

use crate::VERSION;

/// Result of checking a source document. Fields may be added.
#[derive(Clone, Debug, Serialize)]
#[non_exhaustive]
pub struct Report {
    /// No errors (warnings allowed).
    pub ok: bool,
    pub catalog: &'static str,
    pub diagnostics: Vec<Diagnostic>,
}

/// Parse and validate a complete source. Nothing waits: the whole source is there.
pub fn check(src: &str) -> Report {
    let doc = Doc::parse(src, &Limits::default());
    let mut diagnostics = validate_complete(&doc);
    crate::fixes::attach(src, &doc, &mut diagnostics);
    Report {
        ok: !diagnostics.iter().any(|d| d.severity == Severity::Error),
        catalog: VERSION,
        diagnostics,
    }
}

/// All diagnostics for a document that may still be streaming: parser and limit problems
/// first, then catalog checks, capped by [`views_ir::cap`].
///
/// A catalog diagnostic on a node the end of the source is still inside waits until that node
/// is complete, so a half-written attribute, text or child does not flash an error. Those
/// nodes are the open path: the root if it is not complete, then its last child if that is
/// not complete, and so on. The root's own diagnostics (such as `missing-version`) wait while
/// the root is on it. An element an ancestor's closing tag closed (`<Frob>x</Col>`) is not
/// complete either, but the source has moved past it: it is reported. The parser's and the
/// limits' diagnostics are always given.
pub fn validate(doc: &Doc) -> Vec<Diagnostic> {
    let open = open_path(doc);
    let parsed = doc.diagnostics.len();
    let mut all = crate::validate::all(doc);
    let catalog = all.split_off(parsed.min(all.len()));
    all.extend(
        catalog
            .into_iter()
            .filter(|d| d.node.is_none_or(|id| !open.contains(&id))),
    );
    cap(all)
}

/// All diagnostics for a document whose source has fully arrived, capped: nothing waits.
pub fn validate_complete(doc: &Doc) -> Vec<Diagnostic> {
    cap(crate::validate::all(doc))
}

/// The diagnostics of an artifact: [`validate`] while it is streaming (its last change was
/// an append), [`validate_complete`] once its source was given whole or edited.
/// Each carries the fixes that repair it for certain (see [`with_fixes`]).
pub fn validate_artifact(artifact: &Artifact) -> Vec<Diagnostic> {
    let all = if artifact.is_streaming() {
        validate(artifact.doc())
    } else {
        validate_complete(artifact.doc())
    };
    with_fixes(artifact.source(), artifact.doc(), all)
}

/// `diagnostics` of `doc`, parsed from `src`, each with the fixes that repair it for certain:
/// a span of `src` and its replacement (see [`views_ir::Fix`]). [`check`] gives them too.
pub fn with_fixes(src: &str, doc: &Doc, mut diagnostics: Vec<Diagnostic>) -> Vec<Diagnostic> {
    crate::fixes::attach(src, doc, &mut diagnostics);
    diagnostics
}

/// Every content rule on a document, the field-label rule included: a button with only an
/// icon and no name, a field with no label, a heading that skips a level and a password bound
/// to shared state. All are warnings. [`check`] and [`validate`] give the first, third and
/// fourth; a host that wants every field labelled adds these.
pub fn content_rules(doc: &Doc) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    for id in doc.preorder() {
        let n = &doc.nodes[&id];
        if n.kind == views_ir::Kind::Element {
            crate::validate::content::check(doc, n, true, &mut out);
        }
    }
    crate::validate::content::headings(doc, &mut out);
    out
}

/// The nodes the end of the source is still inside, from the root down.
fn open_path(doc: &Doc) -> Vec<NodeId> {
    let mut out = Vec::new();
    let mut at = doc.root_node();
    while let Some(n) = at.filter(|n| !n.complete) {
        out.push(n.id);
        at = n.children.last().and_then(|k| doc.nodes.get(k));
    }
    out
}
