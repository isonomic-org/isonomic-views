// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Tiers of the catalog. The base tier is every component a view may use anywhere. The
//! conversation tier is for views a model writes in a conversation: it adds the chosen agent
//! components of [`CONVERSATION`](crate::CONVERSATION). No tier ever admits a gate (a card
//! that approves, permits or confirms on a person's behalf): consent belongs to the app, and
//! a view must not be able to look like it.

use views_ir::{Artifact, Diagnostic, Doc, Limits, Severity};

use crate::{CONVERSATION, Component, Report, VERSION};

pub use views_runtime::Tier;

/// Whether `tier` admits the component.
pub fn admits(tier: Tier, tag: &str) -> bool {
    if is_gate(tag) {
        return false;
    }
    crate::COMPONENTS.iter().any(|c| c.tag == tag)
        || (tier == Tier::Conversation && CONVERSATION.iter().any(|c| c.tag == tag))
}

/// The components `tier` adds to the base catalog.
pub fn added(tier: Tier) -> &'static [Component] {
    match tier {
        Tier::Conversation => CONVERSATION,
        _ => &[],
    }
}

/// Tags of the gate components of the component library. No tier admits them, and a view that
/// names one gets `gate-component` rather than `unknown-component`.
pub const GATES: &[&str] = &[
    "ApprovalCard",
    "ApprovalStack",
    "ConfirmationCard",
    "PermissionPrompt",
    "TypedConfirmDialog",
];

/// Words that make any tag a gate, whatever else it says: `ApprovePurchase`, `ConsentForm`.
const GATE_WORDS: &[&str] = &["approv", "permission", "consent"];

/// Whether `tag` names a gate: one of [`GATES`], or any tag that speaks of approval,
/// permission or consent.
pub fn is_gate(tag: &str) -> bool {
    let lower = tag.to_ascii_lowercase();
    GATES.contains(&tag) || GATE_WORDS.iter().any(|w| lower.contains(w))
}

/// The diagnostic for a gate named in a view.
pub(crate) fn gate_diagnostic(n: &views_ir::Node) -> Diagnostic {
    Diagnostic::new(
        "gate-component",
        Severity::Error,
        format!(
            "<{}> asks for consent; a view never draws a gate, the app does",
            n.tag
        ),
    )
    .on(n)
    .hint("show what will happen in Text or a Callout, and leave approval to the app")
}

/// The diagnostic for an agent component in a view checked against the base tier.
pub(crate) fn outside_diagnostic(n: &views_ir::Node) -> Diagnostic {
    Diagnostic::new(
        "outside-tier",
        Severity::Error,
        format!(
            "<{}> is drawn only in a view written in a conversation",
            n.tag
        ),
    )
    .on(n)
    .hint("use List, Card or Table instead")
}

/// The diagnostic for actions declared by a view checked against the base tier.
pub(crate) fn outside_actions(root: &views_ir::Node) -> Diagnostic {
    Diagnostic::new(
        "outside-tier",
        Severity::Error,
        "only a view written in a conversation sends actions",
    )
    .on(root)
    .hint("leave actions out, and use call for the host's functions")
}

/// Drop what `tier` admits from diagnostics given against the base tier.
fn admitted(tier: Tier, diagnostics: Vec<Diagnostic>) -> Vec<Diagnostic> {
    match tier {
        Tier::Base => diagnostics,
        _ => diagnostics
            .into_iter()
            .filter(|d| d.code != "outside-tier")
            .collect(),
    }
}

/// [`crate::check`] against a tier.
pub fn check_in(src: &str, tier: Tier) -> Report {
    let doc = Doc::parse(src, &Limits::default());
    let mut diagnostics = validate_complete_in(&doc, tier);
    crate::fixes::attach(src, &doc, &mut diagnostics);
    Report {
        ok: !diagnostics.iter().any(|d| d.severity == Severity::Error),
        catalog: VERSION,
        diagnostics,
    }
}

/// [`crate::validate`] against a tier.
pub fn validate_in(doc: &Doc, tier: Tier) -> Vec<Diagnostic> {
    admitted(tier, crate::validate(doc))
}

/// [`crate::validate_complete`] against a tier.
pub fn validate_complete_in(doc: &Doc, tier: Tier) -> Vec<Diagnostic> {
    admitted(tier, crate::validate_complete(doc))
}

/// [`crate::validate_artifact`] against a tier.
pub fn validate_artifact_in(artifact: &Artifact, tier: Tier) -> Vec<Diagnostic> {
    admitted(tier, crate::validate_artifact(artifact))
}
