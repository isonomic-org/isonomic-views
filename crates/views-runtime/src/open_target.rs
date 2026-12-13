// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! What an `open(target)` may name. The runtime sorts the target into a kind so a host can
//! grant records and refuse addresses without a parser of its own; it never filters. The
//! host receives the whole text and stays the judge.

/// The written kinds of an `open` target.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TargetKind {
    /// `doc:<id>`: a document the host keeps.
    Document,
    /// `<source>:<id>`, as in `orders:42`: a record of one of the host's sources.
    Record,
    /// An `http`, `https` or `mailto` address.
    Address,
    /// Anything else. A host should refuse it.
    Other,
}

impl TargetKind {
    /// The kind's name, as the spec and the guide write it.
    pub fn name(self) -> &'static str {
        match self {
            TargetKind::Document => "document",
            TargetKind::Record => "record",
            TargetKind::Address => "address",
            TargetKind::Other => "other",
        }
    }
}

/// An `open` target as the host is given it: the text, unchanged, and its kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OpenTarget<'a> {
    pub kind: TargetKind,
    pub text: &'a str,
}

impl<'a> OpenTarget<'a> {
    /// `text` with its kind.
    pub fn new(text: &'a str) -> Self {
        OpenTarget {
            kind: target_kind(text),
            text,
        }
    }
}

/// Schemes that are never a record source, whatever follows them.
const NOT_SOURCES: [&str; 14] = [
    "about",
    "blob",
    "data",
    "file",
    "ftp",
    "http",
    "https",
    "intent",
    "javascript",
    "mailto",
    "sms",
    "tel",
    "vbscript",
    "ws",
];

/// The kind of an `open` target. Read on the text as given: a target with spaces or control
/// characters around it, or inside an id, is `Other`.
pub fn target_kind(text: &str) -> TargetKind {
    let Some((head, rest)) = text.split_once(':') else {
        return TargetKind::Other;
    };
    if text.chars().any(|c| c.is_whitespace() || c.is_control()) || rest.is_empty() {
        return TargetKind::Other;
    }
    let scheme = head.to_ascii_lowercase();
    match scheme.as_str() {
        "http" | "https" => {
            let host = rest.strip_prefix("//").unwrap_or("");
            let host = host.split(['/', '?', '#']).next().unwrap_or("");
            if host.is_empty() {
                TargetKind::Other
            } else {
                TargetKind::Address
            }
        }
        "mailto" if rest.contains('@') => TargetKind::Address,
        "doc" if is_id(rest) => TargetKind::Document,
        s if is_source(head) && !NOT_SOURCES.contains(&s) && is_id(rest) => TargetKind::Record,
        _ => TargetKind::Other,
    }
}

/// A source name: a letter, then letters, digits, `_` or `-`.
fn is_source(s: &str) -> bool {
    let mut c = s.chars();
    c.next().is_some_and(|f| f.is_ascii_alphabetic())
        && c.all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

/// An id: letters, digits, `_`, `-` and `.`.
fn is_id(s: &str) -> bool {
    !s.is_empty()
        && s.chars()
            .all(|c| c.is_alphanumeric() || matches!(c, '_' | '-' | '.'))
}
