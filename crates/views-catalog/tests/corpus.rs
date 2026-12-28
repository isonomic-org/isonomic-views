// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The corpus is the test suite: every view validates, every prefix of every view parses with
//! stable IDs, a one-line edit gives a minimal patch, and together the views use every
//! component, every state scope and every action.

use std::collections::BTreeSet;

use views_catalog::{COMPONENTS, PALETTE, PATTERNS, Type, parse_class, validate};
use views_expr::{Expr, Value, parse};
use views_ir::{Doc, Limits, Patch, Severity, apply};

fn corpus() -> Vec<(String, String)> {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../corpus");
    let mut out: Vec<(String, String)> = std::fs::read_dir(dir)
        .expect("corpus directory")
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "view"))
        .map(|p| {
            (
                p.file_stem()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string(),
                std::fs::read_to_string(&p).unwrap_or_default(),
            )
        })
        .collect();
    out.sort();
    out
}

#[test]
fn there_are_at_least_forty_views() {
    assert!(corpus().len() >= 40);
}

#[test]
fn every_view_validates_cleanly() {
    let mut bad = Vec::new();
    for (name, src) in corpus() {
        let doc = Doc::parse(&src, &Limits::default());
        for d in validate(&doc) {
            if d.severity >= Severity::Warning {
                bad.push(format!("{name}: {} {} {:?}", d.code, d.message, d.hint));
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn every_prefix_parses_and_complete_ids_never_change() {
    for (name, src) in corpus() {
        let mut prev = Doc::parse("", &Limits::default());
        for end in 1..=src.len() {
            if !src.is_char_boundary(end) {
                continue;
            }
            let (next, patches) = prev.reparse(&src[..end], &Limits::default());
            for n in prev.nodes.values().filter(|n| n.complete) {
                let m = next
                    .nodes
                    .get(&n.id)
                    .unwrap_or_else(|| panic!("{name}@{end}: <{}> lost its ID", n.tag));
                assert_eq!(m.span.start, n.span.start, "{name}@{end}");
            }
            if end % 97 == 0 || end == src.len() {
                let mut check = prev.clone();
                apply(&mut check, &patches);
                assert_eq!(
                    check.nodes, next.nodes,
                    "{name}@{end}: patches do not reproduce the map"
                );
            }
            prev = next;
        }
    }
}

#[test]
fn a_one_line_edit_gives_a_minimal_patch_set() {
    for (name, src) in corpus() {
        let a = Doc::parse(&src, &Limits::default());
        // Change the first literal title or label.
        let Some(pos) = src.find("label=\"").or_else(|| src.find("title=\"")) else {
            continue;
        };
        let start = src[pos..].find('"').map(|o| pos + o + 1).unwrap_or(pos);
        let edited = format!("{}Edited {}", &src[..start], &src[start..]);
        let (b, patches) = a.reparse(&edited, &Limits::default());
        let visible: Vec<&Patch> = patches.iter().filter(|p| p.is_visible()).collect();
        assert_eq!(visible.len(), 1, "{name}: {visible:?}");
        assert!(matches!(visible[0], Patch::SetProp { .. }), "{name}");
        let same: usize = a.nodes.keys().filter(|id| b.nodes.contains_key(id)).count();
        assert_eq!(same, a.len(), "{name}: every node keeps its ID");
    }
}

#[test]
fn the_corpus_covers_the_catalog_scopes_and_actions() {
    let mut tags = BTreeSet::new();
    let mut text = String::new();
    for (_, src) in corpus() {
        let doc = Doc::parse(&src, &Limits::default());
        tags.extend(doc.nodes.values().map(|n| n.tag.clone()));
        for n in doc.nodes.values() {
            if n.is("Chart") {
                tags.insert(format!("Chart:{}", n.prop("type").unwrap_or("")));
            }
            for b in n.bindings.values() {
                text.push_str(b);
                text.push('\n');
            }
        }
    }
    let missing: Vec<&str> = COMPONENTS
        .iter()
        .map(|c| c.tag)
        .filter(|t| !tags.contains(*t))
        .collect();
    assert!(
        missing.is_empty(),
        "components not in the corpus: {missing:?}"
    );
    for t in [
        "bar",
        "line",
        "area",
        "pie",
        "donut",
        "scatter",
        "sparkline",
        "radar",
        "radial",
        "heatmap",
        "funnel",
    ] {
        assert!(tags.contains(&format!("Chart:{t}")), "chart type {t}");
    }
    for scope in ["local.", "shared.", "data.", "request."] {
        assert!(text.contains(scope), "scope {scope}");
    }
    for action in [
        "set(", "toggle(", "append(", "remove(", "reset(", "query(", "call(", "open(",
    ] {
        assert!(text.contains(action), "action {action}");
    }
}

/// No component's look rests on one view: each is in at least two.
#[test]
fn every_component_is_in_at_least_two_views() {
    let mut views: std::collections::BTreeMap<String, BTreeSet<String>> = Default::default();
    for (name, src) in corpus() {
        let doc = Doc::parse(&src, &Limits::default());
        for n in doc.nodes.values() {
            views.entry(n.tag.clone()).or_default().insert(name.clone());
        }
    }
    let once: Vec<&str> = COMPONENTS
        .iter()
        .map(|c| c.tag)
        .filter(|t| views.get(*t).is_none_or(|v| v.len() < 2))
        .collect();
    assert!(
        once.is_empty(),
        "components in fewer than two views: {once:?}"
    );
}

/// Utilities whose word is a kind of its own: each text size, weight, surface and radius.
const VALUED: &[&str] = &["TextSize", "Font", "Bg", "Rounded"];

/// A utility with its step, ratio or place left out, so `gap-x-2` and `gap-x-5` are one kind,
/// as are `aspect-1/1` and `aspect-16/9`; `text-lg` and `text-sm` are two.
fn kind(word: &str) -> Option<String> {
    let (ok, _) = parse_class(word);
    let u = format!("{:?}", ok.first()?);
    Some(match u.split_once('(') {
        Some((k, _)) if !VALUED.contains(&k) => k.to_string(),
        _ => u,
    })
}

/// Every class word the authoring guide lists, with `N` replaced by a step the utility
/// accepts and `a|b|c` spelled out (`items-start|center` is `items-start items-center`).
/// Breakpoint prefixes are left out: they wrap the other words.
fn guide_words() -> Vec<String> {
    let mut out = Vec::new();
    for (pattern, _) in PATTERNS {
        for w in pattern.split_whitespace().filter(|w| !w.contains(':')) {
            let mut alts = w.split('|');
            let first = alts.next().unwrap_or_default();
            let prefix = first.find('-').map_or("", |i| &first[..=i]);
            let mut words = vec![first.to_string()];
            words.extend(alts.map(|a| format!("{prefix}{a}")));
            for w in words {
                let word = match w.strip_suffix('N') {
                    Some(stem) => ["1", "8"]
                        .iter()
                        .map(|n| format!("{stem}{n}"))
                        .find(|c| parse_class(c).1.is_empty())
                        .unwrap_or(w),
                    None => w,
                };
                assert!(parse_class(&word).1.is_empty(), "{word} does not parse");
                out.push(word);
            }
        }
    }
    out
}

/// Every string literal in an expression.
fn strings(e: &Expr, out: &mut BTreeSet<String>) {
    match e {
        Expr::Lit(Value::Str(s)) => {
            out.insert(s.to_string());
        }
        Expr::Member(b, _) | Expr::Unary(_, b) | Expr::Lambda(_, b) => strings(b, out),
        Expr::Index(a, b) | Expr::Binary(_, a, b) => {
            strings(a, out);
            strings(b, out);
        }
        Expr::Cond(a, b, c) => {
            strings(a, out);
            strings(b, out);
            strings(c, out);
        }
        Expr::Call(_, xs) | Expr::List(xs) => xs.iter().for_each(|x| strings(x, out)),
        Expr::Record(fs) => fs.iter().for_each(|(_, x)| strings(x, out)),
        // Deliberate fallback for a variant a later release may add.
        _ => {}
    }
}

/// The words a `ScrollArea`'s `height` takes, as the catalog lists them.
fn height_words() -> &'static [&'static str] {
    let area = COMPONENTS
        .iter()
        .find(|c| c.tag == "ScrollArea")
        .expect("ScrollArea");
    match area.props.iter().find(|p| p.name == "height").map(|p| p.ty) {
        Some(Type::Enum(words)) => words,
        other => panic!("ScrollArea height is {other:?}"),
    }
}

/// Given every corpus view, when its colours, height words and class words are collected,
/// then every palette name (as a prop or as a string in an expression), every height word the
/// catalog lists for `ScrollArea`'s `height` (used as the `height` of any component: a
/// `ScrollArea`, `Chart` or `Skeleton` takes the same words) and every kind of class the
/// authoring guide lists is used by at least one view.
#[test]
fn the_corpus_uses_every_palette_name_height_word_and_class() {
    let (mut values, mut heights, mut kinds) = (BTreeSet::new(), BTreeSet::new(), BTreeSet::new());
    for (_, src) in corpus() {
        let doc = Doc::parse(&src, &Limits::default());
        for n in doc.nodes.values() {
            values.extend(n.prop("color").map(str::to_string));
            heights.extend(n.prop("height").map(str::to_string));
            for w in n.prop("class").unwrap_or("").split_whitespace() {
                kinds.extend(kind(w));
            }
            for b in n.bindings.values() {
                if let Ok(e) = parse(b) {
                    strings(&e, &mut values);
                }
            }
        }
    }
    let missing: Vec<&str> = PALETTE
        .iter()
        .copied()
        .filter(|c| !values.contains(*c))
        .collect();
    assert!(
        missing.is_empty(),
        "palette names not in the corpus: {missing:?}"
    );
    let words = height_words();
    assert!(words.len() >= 5, "{words:?}");
    let missing: Vec<&str> = words
        .iter()
        .copied()
        .filter(|h| !heights.contains(*h))
        .collect();
    assert!(
        missing.is_empty(),
        "height words not in the corpus: {missing:?}"
    );
    let words = guide_words();
    assert!(words.len() > 60, "found only {} guide words", words.len());
    let missing: Vec<&String> = words
        .iter()
        .filter(|w| kind(w).is_none_or(|k| !kinds.contains(&k)))
        .collect();
    assert!(missing.is_empty(), "classes not in the corpus: {missing:?}");
}
