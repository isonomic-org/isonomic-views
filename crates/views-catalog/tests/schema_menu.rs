// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The JSON Schema allows what the validator allows around menus, and a long wrong name is
//! ruled out by its length alone.

use serde_json::Value;
use views_catalog::{check, json_schema};

/// The definitions the children of `tag` may be, with one reference followed.
fn children_of(s: &Value, tag: &str) -> Vec<String> {
    let items = &s["$defs"][tag]["properties"]["children"]["items"];
    let target = items["$ref"].as_str().unwrap().rsplit('/').next().unwrap();
    s["$defs"][target]["anyOf"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| {
            r["$ref"]
                .as_str()
                .unwrap()
                .rsplit('/')
                .next()
                .unwrap()
                .to_string()
        })
        .collect()
}

#[test]
fn the_schema_allows_a_menu_item_inside_a_branch_or_loop_of_a_menu() {
    let src = r#"<View version="0.1"><Menu label="m"><If when={local.a}><MenuItem label="a" /></If><Else><MenuItem label="b" /></Else><For each={data.xs}><MenuItem label={item} /></For></Menu></View>"#;
    assert!(check(src).diagnostics.is_empty());
    let s = json_schema();
    for tag in ["If", "Else", "For"] {
        let allowed = children_of(&s, tag);
        assert!(
            allowed.iter().any(|t| t == "MenuItem"),
            "{tag}: {allowed:?}"
        );
        assert!(allowed.iter().any(|t| t == "Text"), "{tag}: {allowed:?}");
    }
}

#[test]
fn other_containers_still_leave_out_a_menu_item() {
    let s = json_schema();
    let allowed = children_of(&s, "Card");
    assert!(!allowed.iter().any(|t| t == "MenuItem"), "{allowed:?}");
}

#[test]
fn a_long_wrong_icon_name_is_one_bad_value() {
    let src = format!(
        r#"<View version="0.1"><Icon name="{}" /></View>"#,
        "star-".repeat(2000)
    );
    // Every icon name is far shorter than 10,000 characters, so the length gap alone rules
    // each one out as a near name and no edit distance is worked out.
    let r = check(&src);
    assert_eq!(r.diagnostics.len(), 1);
    assert_eq!(r.diagnostics[0].code, "bad-value");
}

#[test]
fn a_hint_never_differs_in_length_by_more_than_its_distance_allows() {
    // A word one past the allowed length gap from its only candidate gets no hint; one at the
    // gap still does.
    let cand = ["abcdefghi"];
    assert_eq!(
        views_catalog::closest("abcdefghixyz", cand.iter().copied()),
        Some("abcdefghi")
    );
    assert_eq!(
        views_catalog::closest("abcdefghixyzw", cand.iter().copied()),
        None
    );
}

#[test]
fn a_near_icon_name_still_gets_its_hint() {
    let r = check(r#"<View version="0.1"><Icon name="stra" /></View>"#);
    assert_eq!(r.diagnostics.len(), 1);
    let d = format!("{:?}", r.diagnostics[0]);
    assert!(d.contains("star"), "{d}");
}
