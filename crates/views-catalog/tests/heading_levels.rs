// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The `level` of a `Heading`: 1 (largest) to 4, 2 when there is none. A constant outside
//! them is a `bad-value`, a computed one is drawn at the nearest level, and the schema
//! allows only the four.

use views_catalog::{check, heading_level, json_schema};

fn codes(src: &str) -> Vec<String> {
    check(src).diagnostics.into_iter().map(|d| d.code).collect()
}

fn heading(level: &str) -> String {
    format!(r#"<View version="0.1" local={{{{ n: 3 }}}}><Heading {level}>A</Heading></View>"#)
}

#[test]
fn the_four_levels_and_a_computed_one_are_accepted() {
    for ok in [
        "level={1}",
        "level={2}",
        "level={3}",
        "level={4}",
        r#"level="3""#,
        r#"level=" 4 ""#,
        "level={local.n}",
        "",
    ] {
        let src = heading(ok);
        assert!(codes(&src).is_empty(), "{src}: {:?}", codes(&src));
    }
}

#[test]
fn a_constant_outside_the_four_levels_is_a_bad_value() {
    for bad in [
        "level={0}",
        "level={5}",
        "level={2.5}",
        "level={-1}",
        "level={1000000000}",
        r#"level="0""#,
        r#"level="big""#,
    ] {
        let src = heading(bad);
        assert_eq!(codes(&src), ["bad-value"], "{src}");
    }
    let d = check(&heading("level={5}")).diagnostics.remove(0);
    assert_eq!(
        d.hint.as_deref(),
        Some("use 1, 2, 3 or 4; 1 is the largest")
    );
}

#[test]
fn a_computed_level_is_drawn_at_the_nearest_level() {
    let cases = [
        (Some(1.0), 1),
        (Some(2.0), 2),
        (Some(3.0), 3),
        (Some(4.0), 4),
        (Some(0.0), 1),
        (Some(-1.0), 1),
        (Some(f64::NEG_INFINITY), 1),
        (Some(5.0), 4),
        (Some(1e9), 4),
        (Some(f64::INFINITY), 4),
        (Some(2.5), 2),
        (Some(3.99), 3),
        (Some(f64::NAN), 2),
        (None, 2),
    ];
    for (v, want) in cases {
        assert_eq!(heading_level(v), want, "{v:?}");
    }
}

#[test]
fn the_schema_allows_only_the_four_levels() {
    let schema = json_schema();
    let level = &schema["$defs"]["Heading"]["properties"]["props"]["properties"]["level"];
    let literal = &level["anyOf"][0];
    assert_eq!(literal["type"], "integer", "level is {level}");
    assert_eq!(literal["minimum"], 1, "level is {level}");
    assert_eq!(literal["maximum"], 4, "level is {level}");
    // A formula is still allowed.
    assert_eq!(level["anyOf"][1]["$ref"], "#/$defs/expr");
}
