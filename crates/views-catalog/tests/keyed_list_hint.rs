// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! What a writer of views is told about keyed loop instances: the `unkeyed-list` hint and
//! the authoring guide.

use views_catalog::{COMPONENTS, authoring_guide, check};

const UNKEYED_SORTED: &str = r#"<View version="0.1" local={{ rows: [] }}>
  <For each={sortBy(local.rows, r => r.rank)} as="r">
    <TextField label={r.name} />
  </For>
</View>"#;

/// Given a `For` without `key` over `sortBy(...)` holding a text field, when the
/// view is checked, then there is one `unkeyed-list` warning on the `For`, with a span and a
/// hint that names `key=`.
#[test]
fn an_unkeyed_derived_list_with_a_field_gets_an_unkeyed_list_hint() {
    let report = check(UNKEYED_SORTED);
    let hits: Vec<_> = report
        .diagnostics
        .iter()
        .filter(|d| d.code == "unkeyed-list")
        .collect();
    assert_eq!(hits.len(), 1, "{:?}", report.diagnostics);
    let d = hits[0];
    assert_eq!(format!("{:?}", d.severity), "Warning");
    let span = d.span.expect("a span");
    assert!(UNKEYED_SORTED[span.start..span.end].starts_with("<For"));
    assert!(d.hint.as_deref().is_some_and(|h| h.contains("key=")));
}

/// Given the same loop with `key={r.id}`, or an unkeyed loop over a stored list or a
/// literal list, or an unkeyed derived loop that holds only text, when each is checked, then none gets
/// `unkeyed-list`.
#[test]
fn keyed_stored_or_stateless_loops_get_no_unkeyed_list_hint() {
    let keyed = UNKEYED_SORTED.replace("as=\"r\">", "as=\"r\" key={r.id}>");
    let stored = r#"<View version="0.1" local={{ rows: [] }}>
  <For each={local.rows} as="r"><TextField bind={r.name} /></For>
</View>"#;
    let stateless = r#"<View version="0.1" local={{ rows: [] }}>
  <For each={sortBy(local.rows, r => r.rank)} as="r"><Text>{r.name}</Text></For>
</View>"#;
    let literal = r#"<View version="0.1">
  <For each={[1, 2]} as="r"><TextField label="x" /></For>
</View>"#;
    for src in [keyed.as_str(), stored, stateless, literal] {
        let r = check(src);
        assert!(
            !r.diagnostics.iter().any(|d| d.code == "unkeyed-list"),
            "{src}: {:?}",
            r.diagnostics
        );
    }
    // The hint must exist for the unkeyed derived case, or this test proves nothing.
    assert!(
        check(UNKEYED_SORTED)
            .diagnostics
            .iter()
            .any(|d| d.code == "unkeyed-list")
    );
}

/// Given the authoring guide and the `For` entry of the catalog, when a model
/// reads them, then both say that `key={item.id}` keeps a row's state when a sorted or
/// filtered list changes order.
#[test]
fn the_guide_and_the_for_entry_teach_key() {
    let guide = authoring_guide(&[]);
    let for_line = guide
        .lines()
        .find(|l| l.contains("<For") && l.contains("key="));
    assert!(for_line.is_some(), "the guide has no <For ... key=> line");
    let entry = COMPONENTS.iter().find(|c| c.tag == "For").unwrap();
    assert!(
        entry.doc.contains("key") || entry.example.contains("key="),
        "{} / {}",
        entry.doc,
        entry.example
    );
}
