// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The fixes a check offers: where a diagnostic's repair is certain (one near name, one place
//! in the source), it carries the span and the replacement. A misspelt tag is renamed at both
//! ends, a misspelt prop, option, tone, color, icon, function or action is replaced, and text
//! bare in a container is wrapped in `<Text>`. Anything less certain keeps only its hint.

use views_ir::{Diagnostic, Doc, Fix, Kind, Node, Span};

use crate::{COMPONENTS, Type, UNIVERSAL, closest, component, icons, tokens};

/// Give each diagnostic of `doc`, parsed from `src`, the fixes that repair it for certain.
pub(crate) fn attach(src: &str, doc: &Doc, diags: &mut [Diagnostic]) {
    for d in diags.iter_mut().filter(|d| d.fixes.is_empty()) {
        let Some(n) = d.node.and_then(|id| doc.node(id)) else {
            continue;
        };
        if src.get(n.span.start..n.span.end).is_none() {
            continue;
        }
        d.fixes = fixes(src, doc, n, d);
    }
}

fn fixes(src: &str, doc: &Doc, n: &Node, d: &Diagnostic) -> Vec<Fix> {
    let quoted = || between(&d.message, "'", "'");
    let head = head(src, doc, n);
    match d.code.as_str() {
        "unknown-component" => {
            // A template used before its `Define` is moved, not renamed to a near component.
            let defined = (doc.nodes.values())
                .any(|o| o.is("Define") && o.prop("name") == Some(n.tag.as_str()));
            if defined {
                return vec![];
            }
            let Some(to) = closest(&n.tag, COMPONENTS.iter().map(|c| c.tag)) else {
                return vec![];
            };
            rename_tag(src, n, to)
        }
        "unknown-prop" => {
            let (Some(c), Some(name)) = (component(&n.tag), quoted()) else {
                return vec![];
            };
            let names = c.props.iter().chain(UNIVERSAL.iter()).map(|p| p.name);
            match closest(name, names) {
                Some(to) => one(attribute(src, head, name), to),
                None => vec![],
            }
        }
        "bad-value" => {
            let (Some(c), Some((prop, rest))) = (component(&n.tag), d.message.split_once(": '"))
            else {
                return vec![];
            };
            let (Some(p), Some(v)) = (c.prop(prop), rest.split_once('\'').map(|x| x.0)) else {
                return vec![];
            };
            let to = match p.ty {
                Type::Enum(opts) => closest(v, opts.iter().copied()),
                Type::Tone => closest(v, tokens::TONES.iter().copied()),
                Type::Color => closest(v, tokens::PALETTE.iter().copied()),
                Type::Icon => match icons::suggest_icons(v).as_slice() {
                    [one] => Some(*one),
                    _ => None,
                },
                _ => None,
            };
            match to {
                Some(to) => one(value(src, head, prop, v), to),
                None => vec![],
            }
        }
        "unknown-function" | "bad-action" => {
            let Some(to) = d.hint.as_deref().and_then(meant) else {
                return vec![];
            };
            let name = match d.code.as_str() {
                "bad-action" => between(&d.message, ": '", "' is not an action"),
                _ => quoted(),
            };
            let region = match n.kind {
                Kind::Element => head,
                _ => n.span,
            };
            match name {
                Some(name) => one(call(src, region, name), to),
                None => vec![],
            }
        }
        "bare-text" => {
            let text = &src[n.span.start..n.span.end];
            let trimmed = text.trim();
            if trimmed.is_empty() || trimmed.contains('<') {
                return vec![];
            }
            let start = n.span.start + (text.len() - text.trim_start().len());
            let span = Span {
                start,
                end: start + trimmed.len(),
            };
            vec![Fix::new(span, format!("<Text>{trimmed}</Text>"))]
        }
        _ => vec![],
    }
}

/// The name a hint means: the one in `did you mean 'x'?`, `<x>` or `x()`.
fn meant(hint: &str) -> Option<&str> {
    let s = hint.strip_prefix("did you mean ")?.strip_suffix('?')?;
    let s = s
        .trim_start_matches(['\'', '<'])
        .trim_end_matches(['\'', '>']);
    let s = s.strip_suffix("()").unwrap_or(s);
    (!s.is_empty() && !s.contains([' ', ','])).then_some(s)
}

fn between<'a>(s: &'a str, open: &str, close: &str) -> Option<&'a str> {
    let rest = &s[s.find(open)? + open.len()..];
    Some(&rest[..rest.find(close)?])
}

fn one(span: Option<Span>, to: &str) -> Vec<Fix> {
    span.map(|s| Fix::new(s, to)).into_iter().collect()
}

/// The opening tag of `n` and what follows it up to its first child: where its attributes are.
fn head(src: &str, doc: &Doc, n: &Node) -> Span {
    let first = (n.children.first())
        .and_then(|k| doc.node(*k))
        .map(|k| k.span.start);
    let end = first.unwrap_or(n.span.end).clamp(n.span.start, src.len());
    Span {
        start: n.span.start,
        end,
    }
}

/// The places in `src[region]` where `word` stands alone (no name character either side), as
/// absolute spans, where `after` accepts what follows.
fn alone(src: &str, region: Span, word: &str, after: impl Fn(&str) -> bool) -> Vec<Span> {
    let part = &src[region.start..region.end];
    let is_name = |c: char| c.is_alphanumeric() || c == '_' || c == '-' || c == '.';
    (part.match_indices(word))
        .filter(|(i, _)| !part[..*i].chars().next_back().is_some_and(is_name))
        .filter(|(i, _)| {
            let rest = &part[i + word.len()..];
            !rest.chars().next().is_some_and(is_name) && after(rest)
        })
        .map(|(i, _)| Span {
            start: region.start + i,
            end: region.start + i + word.len(),
        })
        .collect()
}

fn single(spans: Vec<Span>) -> Option<Span> {
    match spans.as_slice() {
        [s] => Some(*s),
        _ => None,
    }
}

fn attribute(src: &str, head: Span, name: &str) -> Option<Span> {
    single(alone(src, head, name, |rest| {
        let rest = rest.trim_start();
        rest.starts_with('=') || rest.starts_with('/') || rest.starts_with('>') || rest.is_empty()
    }))
}

fn value(src: &str, head: Span, prop: &str, v: &str) -> Option<Span> {
    let names = alone(src, head, prop, |rest| rest.trim_start().starts_with('='));
    let mut found = names.into_iter().filter_map(|s| {
        let rest = &src[s.end..head.end];
        let eq = rest.find('=')?;
        let after = rest[eq + 1..].trim_start();
        let quote = after.chars().next().filter(|q| *q == '"' || *q == '\'')?;
        let inner = after[1..].strip_prefix(v)?;
        inner.starts_with(quote).then(|| {
            let start = s.end + eq + 1 + (rest[eq + 1..].len() - after.len()) + 1;
            Span {
                start,
                end: start + v.len(),
            }
        })
    });
    let first = found.next();
    found.next().is_none().then_some(first).flatten()
}

fn call(src: &str, region: Span, name: &str) -> Option<Span> {
    single(alone(src, region, name, |rest| {
        rest.trim_start().starts_with('(')
    }))
}

/// The two fixes that rename the element `n` to `to`: its opening tag's name and, when it has
/// one, its closing tag's.
pub(crate) fn rename_tag(src: &str, n: &Node, to: &str) -> Vec<Fix> {
    let tag = n.tag.as_str();
    let open = n.span.start + 1;
    if src.get(open..open + tag.len()) != Some(tag) || !src[..open].ends_with('<') {
        return vec![];
    }
    let mut out = vec![Fix::new(
        Span {
            start: open,
            end: open + tag.len(),
        },
        to,
    )];
    let close = format!("</{tag}>");
    if n.span.end > open + tag.len() && src[..n.span.end].ends_with(&close) {
        let end = n.span.end - 1;
        out.push(Fix::new(
            Span {
                start: end - tag.len(),
                end,
            },
            to,
        ));
    }
    out
}
