// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! What a `bind` may name: a field of `local` or `shared`, or a loop item that stands for a
//! stored row (the item of a `For` over a stored list, at any depth of loops). The index of
//! a loop and the item of a computed list (`filter(...)`, a literal list) stand for nothing
//! stored, so a write through them would be lost. The runtime refuses the same writes.

use std::collections::BTreeMap;

use views_ir::{Diagnostic, Doc, Node, Severity};

use super::scope::own_vars;

/// Report `bad-bind` when the bind source `src` of prop `prop` names nothing writable.
pub(super) fn check(doc: &Doc, n: &Node, prop: &str, src: &str, out: &mut Vec<Diagnostic>) {
    let Ok(e) = views_expr::parse(src) else {
        return;
    };
    let path = e.as_path().unwrap_or_default();
    let stored = stored_names(doc, n);
    let Some(root) = path.first() else {
        return out.push(bad(
            n,
            prop,
            "data is read-only; computed values cannot be bound",
        ));
    };
    let hint = match stored.get(root) {
        Some(Name::Scope) if path.len() == 1 => {
            format!("{root} is a whole scope; name a field, like {root}.x")
        }
        Some(Name::Scope | Name::Row) => return,
        Some(Name::Other) if matches!(root.as_str(), "local" | "saved" | "shared") => {
            format!("'{root}' here is a loop variable; give the loop another name, such as row")
        }
        Some(Name::Other) => format!(
            "'{root}' is a position or an item of a computed list; loop over the stored \
             list (For each={{local.rows}}) and put an If inside"
        ),
        None => "data is read-only; computed values cannot be bound".to_string(),
    };
    out.push(bad(n, prop, &hint));
}

fn bad(n: &Node, prop: &str, hint: &str) -> Diagnostic {
    Diagnostic::new(
        "bad-bind",
        Severity::Error,
        format!("{prop} must name writable state, like local.x or shared.x"),
    )
    .on(n)
    .hint(hint)
}

#[derive(Clone, Copy)]
enum Name {
    /// `local` or `shared` itself.
    Scope,
    /// A loop item standing for a stored row.
    Row,
    /// A loop index, or an item of a computed list.
    Other,
}

/// Every name in reach at `n` and whether it stands for stored, writable state: the scopes
/// `local` and `shared`, then, from the outermost loop in, each loop's item (stored when its
/// list is a path through a stored name) and its index (never stored). An inner name hides
/// an outer one, as when read.
fn stored_names(doc: &Doc, n: &Node) -> BTreeMap<String, Name> {
    let mut names: BTreeMap<String, Name> = [
        ("local".to_string(), Name::Scope),
        ("saved".to_string(), Name::Scope),
        ("shared".to_string(), Name::Scope),
    ]
    .into();
    let mut loops: Vec<&Node> = doc
        .ancestors(n.id)
        .filter(|a| !(a.tag == "Table" && n.parent == Some(a.id)))
        .filter(|a| !own_vars(a).is_empty())
        .collect();
    loops.reverse();
    for l in loops {
        let list = if l.tag == "Table" { "rows" } else { "each" };
        let stored = l
            .bindings
            .get(list)
            .and_then(|src| views_expr::parse(src).ok())
            .and_then(|e| e.as_path())
            .and_then(|p| p.first().and_then(|r| names.get(r).copied()))
            .map_or(Name::Other, |r| match r {
                Name::Scope | Name::Row => Name::Row,
                Name::Other => Name::Other,
            });
        let vars = own_vars(l);
        names.insert(vars[0].clone(), stored);
        names.insert(vars[1].clone(), Name::Other);
    }
    names
}
