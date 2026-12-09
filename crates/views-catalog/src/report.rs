// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! What checking a view returns: diagnostics that wait for a node to finish streaming, and
//! one mistake repeated reported once with a count.

use serde::Serialize;
use views_ir::{Diagnostic, Doc, Limits, Severity, cap};

use crate::VERSION;

/// Result of checking a source document.
#[derive(Clone, Debug, Serialize)]
pub struct Report {
    /// No errors (warnings allowed).
    pub ok: bool,
    pub catalog: &'static str,
    pub diagnostics: Vec<Diagnostic>,
}

/// Parse and validate a complete source. Nothing waits: the whole source is there.
pub fn check(src: &str) -> Report {
    let doc = Doc::parse(src, &Limits::default());
    let diagnostics = validate_complete(&doc);
    Report {
        ok: !diagnostics.iter().any(|d| d.severity == Severity::Error),
        catalog: VERSION,
        diagnostics,
    }
}

/// All diagnostics for a document that may still be streaming: parser and limit problems
/// first, then catalog checks, capped by [`views_ir::cap`].
///
/// A catalog diagnostic on a node that is not complete yet (its tag, its text or its
/// expression is still arriving, or its closing tag has not come) is left out until the node
/// is complete, so a half-written attribute or child does not flash an error. The parser's
/// and the limits' diagnostics are always given.
pub fn validate(doc: &Doc) -> Vec<Diagnostic> {
    let parsed = doc.diagnostics.len();
    let mut all = crate::validate::all(doc);
    let catalog = all.split_off(parsed.min(all.len()));
    all.extend(catalog.into_iter().filter(|d| {
        d.node
            .and_then(|id| doc.nodes.get(&id))
            .is_none_or(|n| n.complete)
    }));
    cap(all)
}

/// All diagnostics for a document whose source has fully arrived, capped: nothing waits for a
/// node to be complete. For a stream that has ended with elements still open.
pub fn validate_complete(doc: &Doc) -> Vec<Diagnostic> {
    cap(crate::validate::all(doc))
}
