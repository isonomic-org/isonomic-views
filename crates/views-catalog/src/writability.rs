// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Scoring how well a model writes views. A brief asks for a view in plain words and says
//! what the answer must use; each answer a model gave for it (prose around the view allowed)
//! is scored for whether a view was found in it, whether it validates as written and after
//! the safe repairs, whether the runtime evaluates it without an error, whether it meets the
//! accessibility expectations (labels on fields and icon buttons, alt text on images), and
//! how long it is. A brief passes when at least [`PASS_RATE`] of its answers pass, so one
//! unlucky run does not fail it. Nothing here calls a model: the answers are collected
//! elsewhere and scored offline, the same way every time.

use std::rc::Rc;

use views_ir::{Doc, Kind, Limits, Severity, markup};
use views_runtime::{DenyAll, Frame, MemoryStore, Runtime};

use crate::{check, repair};

/// The share of a brief's answers that must pass for the brief to pass.
pub const PASS_RATE: f64 = 0.8;

/// A brief: a name, the request, the tags the answer must use, and whether accessibility is
/// checked. Fields may be added.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Brief {
    pub name: String,
    pub request: String,
    pub needs: Vec<String>,
    pub a11y: bool,
}

impl Brief {
    /// Read a brief: header lines `needs: Tag Tag` and `a11y: yes`, a line `---`, then the
    /// request. Without a `---` line the whole text is the request.
    pub fn parse(name: &str, text: &str) -> Brief {
        let (head, request) = text.split_once("\n---\n").unwrap_or(("", text));
        let mut b = Brief {
            name: name.to_string(),
            request: request.trim().to_string(),
            needs: vec![],
            a11y: false,
        };
        for line in head.lines() {
            match line.split_once(':') {
                Some(("needs", v)) => b.needs = v.split_whitespace().map(str::to_string).collect(),
                Some(("a11y", v)) => b.a11y = v.trim() == "yes",
                _ => {}
            }
        }
        b
    }
}

/// The score of one answer. Fields may be added.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Score {
    /// Exactly one view was found in the answer.
    pub found: bool,
    /// The view validates with no error as written (prose and fence aside).
    pub valid: bool,
    /// It validates after [`crate::repair`].
    pub repaired: bool,
    /// The runtime evaluates it with no error.
    pub runs: bool,
    /// It uses every tag the brief needs.
    pub needs: bool,
    /// Fields and icon buttons are labelled and images have alt text.
    pub accessible: bool,
    /// Its length in tokens, counted roughly as one per four bytes.
    pub tokens: usize,
}

impl Score {
    /// Whether the answer passes: a view was found, it validates as written, runs, uses
    /// what the brief needs, and is accessible where the brief asks.
    pub fn passed(&self) -> bool {
        self.found && self.valid && self.runs && self.needs && self.accessible
    }
}

/// Score `answer`, given for `brief`.
pub fn score(brief: &Brief, answer: &str) -> Score {
    let views = markup::views_in(answer);
    let view = match views.as_slice() {
        [v] => v.as_str(),
        _ => answer,
    };
    let report = check(view);
    let doc = Doc::parse(view, &Limits::default());
    let used = |tag: &str| doc.nodes.values().any(|n| n.is(tag));
    Score {
        found: views.len() == 1,
        valid: report.ok,
        repaired: check(&repair(view).source).ok,
        runs: runs(&doc),
        needs: brief.needs.iter().all(|t| used(t)),
        accessible: !brief.a11y
            || (!report.diagnostics.iter().any(|d| {
                matches!(
                    d.code.as_str(),
                    "field-without-label" | "icon-button-without-label"
                )
            }) && images_have_alt(&doc)),
        tokens: view.len().div_ceil(4),
    }
}

/// Whether every prop of every node outside a loop evaluates without an error, with a host
/// that grants nothing.
fn runs(doc: &Doc) -> bool {
    let Some(root) = doc.root else { return false };
    let rt = Runtime::new(
        doc.clone(),
        Rc::new(DenyAll),
        MemoryStore::handle(),
        Limits::default(),
    );
    let mut todo = vec![root];
    while let Some(id) = todo.pop() {
        let Some(n) = doc.node(id) else { continue };
        // Event props are actions, run when something happens, not values; a loop's other
        // props and its content are read once per item.
        let a_loop = matches!(n.tag.as_str(), "For" | "List" | "Table");
        let read = |p: &&String| {
            !p.starts_with("on") && (!a_loop || matches!(p.as_str(), "each" | "items" | "rows"))
        };
        for prop in n.bindings.keys().filter(read) {
            rt.eval(id, prop, &Frame::root());
        }
        if !a_loop {
            todo.extend(&n.children);
        }
    }
    !rt.diagnostics()
        .iter()
        .any(|d| d.severity == Severity::Error && d.code == "expr-eval")
}

fn images_have_alt(doc: &Doc) -> bool {
    (doc.nodes.values())
        .filter(|n| n.kind == Kind::Element && n.is("Image"))
        .all(|n| n.prop("alt").is_some_and(|a| !a.trim().is_empty()) || n.binding("alt").is_some())
}

/// A brief's scores over its answers. Fields may be added.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Summary {
    pub answers: usize,
    pub passed: usize,
    pub valid: usize,
    pub repaired: usize,
    pub runs: usize,
    pub mean_tokens: usize,
}

impl Summary {
    pub fn of(scores: &[Score]) -> Summary {
        let count = |f: fn(&Score) -> bool| scores.iter().filter(|s| f(s)).count();
        Summary {
            answers: scores.len(),
            passed: count(Score::passed),
            valid: count(|s| s.valid),
            repaired: count(|s| s.repaired),
            runs: count(|s| s.runs),
            mean_tokens: (scores.iter().map(|s| s.tokens).sum::<usize>())
                .checked_div(scores.len())
                .unwrap_or(0),
        }
    }

    /// Whether the brief passes: it has answers and at least [`PASS_RATE`] of them pass.
    pub fn passes(&self) -> bool {
        self.answers > 0 && self.passed as f64 >= PASS_RATE * self.answers as f64
    }
}

/// The header of [`table_row`]'s rows.
pub const TABLE_HEADER: &str =
    "catalog\tbrief\tanswers\tpassed\tvalid\trepaired\truns\tmean_tokens";

/// One row of the score table, tab separated, for catalog `version`.
pub fn table_row(version: &str, brief: &str, s: &Summary) -> String {
    format!(
        "{version}\t{brief}\t{}\t{}\t{}\t{}\t{}\t{}",
        s.answers, s.passed, s.valid, s.repaired, s.runs, s.mean_tokens
    )
}
