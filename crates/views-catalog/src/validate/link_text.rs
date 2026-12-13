// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! A link whose words name one place and whose target is another.

use views_ir::{Diagnostic, Doc, Kind, Node, Severity};

/// Warn when the text of a `Link` reads as a web address whose site is not the one its `to`
/// opens. Words that are not an address, and a target written as a formula, are left alone.
pub(super) fn check(doc: &Doc, n: &Node, out: &mut Vec<Diagnostic>) {
    let Some(to) = n.prop("to") else { return };
    let mut text = String::new();
    words(doc, n, &mut text);
    let Some(named) = site(text.trim()) else {
        return;
    };
    let opens = to
        .split_once("://")
        .filter(|(s, _)| matches!(s.to_ascii_lowercase().as_str(), "http" | "https"))
        .and_then(|(_, rest)| site(rest));
    if opens.as_deref() == Some(named.as_str()) {
        return;
    }
    out.push(
        Diagnostic::new(
            "bad-value",
            Severity::Warning,
            format!("the link's text names {named}, but it opens \"{to}\""),
        )
        .on(n)
        .hint("make the text say where the link goes, or use plain words"),
    );
}

/// The text of a node and everything inside it, as the reader sees it.
fn words(doc: &Doc, n: &Node, out: &mut String) {
    if n.kind == Kind::Text {
        out.push_str(&n.text);
    }
    for c in n.children.iter().filter_map(|c| doc.nodes.get(c)) {
        words(doc, c, out);
    }
}

/// The site a text names when it reads as a web address (`docs.example.test`,
/// `https://www.example.test/a`), lower-cased and without `www.`.
fn site(text: &str) -> Option<String> {
    let rest = text
        .split_once("://")
        .map_or(text, |(_, r)| r)
        .split(['/', '?', '#'])
        .next()?;
    let host = rest.rsplit_once('@').map_or(rest, |(_, h)| h);
    let host = host.split(':').next()?.to_ascii_lowercase();
    let host = host.strip_prefix("www.").unwrap_or(&host).to_string();
    let labels: Vec<&str> = host.split('.').collect();
    let ok = labels.len() >= 2
        && labels
            .iter()
            .all(|l| !l.is_empty() && l.chars().all(|c| c.is_alphanumeric() || c == '-'))
        && labels
            .last()
            .is_some_and(|t| t.len() >= 2 && t.chars().all(|c| c.is_alphabetic()));
    ok.then_some(host)
}
