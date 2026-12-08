// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The JSON Schema allows what the validator allows around menus, and a long wrong name is
//! checked quickly.

use std::time::{Duration, Instant};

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
fn a_long_wrong_icon_name_is_checked_quickly() {
    let src = format!(
        r#"<View version="0.1"><Icon name="{}" /></View>"#,
        "star-".repeat(2000)
    );
    let start = Instant::now();
    let r = check(&src);
    let took = start.elapsed();
    assert_eq!(r.diagnostics.len(), 1);
    assert_eq!(r.diagnostics[0].code, "bad-value");
    assert!(took < Duration::from_secs(1), "took {took:?}");
}

#[test]
fn a_near_icon_name_still_gets_its_hint() {
    let r = check(r#"<View version="0.1"><Icon name="stra" /></View>"#);
    assert_eq!(r.diagnostics.len(), 1);
    let d = format!("{:?}", r.diagnostics[0]);
    assert!(d.contains("star"), "{d}");
}
