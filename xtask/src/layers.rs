// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The headless crates stand in layers: each may depend only on the workspace crates before it
//! in [`crate::HEADLESS`], so `views-expr` depends on no other crate here (rule 4) and no
//! crate reaches back up. Every kind of dependency counts: normal, build and dev.

use std::collections::BTreeMap;

/// What breaks the order: `(crate, dependency)` pairs where a headless crate depends on a
/// workspace crate that is not before it. `deps` maps each crate name to the names of its
/// direct dependencies; `workspace` says whether a name is a crate of this workspace.
pub fn breaks(
    order: &[&str],
    deps: &BTreeMap<String, Vec<String>>,
    workspace: impl Fn(&str) -> bool,
) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for (i, krate) in order.iter().enumerate() {
        for dep in deps.get(*krate).into_iter().flatten() {
            if workspace(dep) && !order[..i].contains(&dep.as_str()) {
                out.push((krate.to_string(), dep.clone()));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const ORDER: &[&str] = &["views-expr", "views-markup", "views-ir"];

    fn deps(pairs: &[(&str, &[&str])]) -> BTreeMap<String, Vec<String>> {
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.iter().map(|s| s.to_string()).collect()))
            .collect()
    }

    fn ours(name: &str) -> bool {
        name.starts_with("views-")
    }

    #[test]
    fn dependencies_down_the_order_are_allowed() {
        let d = deps(&[
            ("views-expr", &["serde"]),
            ("views-ir", &["views-markup", "views-expr", "serde"]),
        ]);
        assert!(breaks(ORDER, &d, ours).is_empty());
    }

    #[test]
    fn the_expression_crate_may_depend_on_no_crate_here() {
        let d = deps(&[("views-expr", &["views-markup"])]);
        assert_eq!(
            breaks(ORDER, &d, ours),
            [("views-expr".to_string(), "views-markup".to_string())]
        );
    }

    #[test]
    fn a_dependency_back_up_the_order_or_outside_it_is_reported() {
        let d = deps(&[("views-markup", &["views-ir", "views-gpui", "serde"])]);
        assert_eq!(
            breaks(ORDER, &d, ours),
            [
                ("views-markup".to_string(), "views-ir".to_string()),
                ("views-markup".to_string(), "views-gpui".to_string()),
            ]
        );
    }
}
