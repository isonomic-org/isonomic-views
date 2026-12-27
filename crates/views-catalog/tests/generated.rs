// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The artifacts generated from the catalog: the JSON Schema and the authoring guide that
//! `cargo xtask guide` writes, and the guide's contents.

use std::{collections::BTreeSet, fs, path::PathBuf};

use views_catalog::{
    COMMON_ICONS, COMPONENTS, GUIDE_EXAMPLES, INLINE_TAGS, Type, authoring_guide, check, icons,
    json_schema,
};

/// The repository's root, two levels above this crate.
fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The guide as `cargo xtask guide` builds it: with the six corpus examples.
fn full_guide() -> String {
    let examples: Vec<(String, String)> = GUIDE_EXAMPLES
        .iter()
        .map(|n| {
            let path = root().join("corpus").join(format!("{n}.view"));
            (n.to_string(), fs::read_to_string(path).unwrap_or_default())
        })
        .collect();
    let refs: Vec<(&str, &str)> = examples
        .iter()
        .map(|(a, b)| (a.as_str(), b.as_str()))
        .collect();
    authoring_guide(&refs)
}

/// Given the generated schema, when it is read, then it names JSON Schema 2020-12, has one definition per catalog component, and an expression is an object with one `$expr` text.
#[test]
fn the_schema_is_2020_12_with_a_definition_per_component() {
    let s = json_schema();
    assert_eq!(s["$schema"], "https://json-schema.org/draft/2020-12/schema");
    for c in COMPONENTS {
        assert!(s["$defs"][c.tag].is_object(), "{}", c.tag);
    }
    let expr = &s["$defs"]["expr"];
    assert_eq!(expr["type"], "object");
    assert_eq!(expr["properties"]["$expr"]["type"], "string");
    assert_eq!(expr["required"][0], "$expr");
}

/// Given every component and every prop of the catalog, when the schema is read, then each prop appears under its component, each required prop is listed as required, and a literal-only prop does not accept an expression.
#[test]
fn every_prop_is_in_the_schema_with_its_rule() {
    let s = json_schema();
    for c in COMPONENTS {
        let props = &s["$defs"][c.tag]["properties"]["props"];
        for p in c.props {
            let def = &props["properties"][p.name];
            assert!(!def.is_null(), "{}.{}", c.tag, p.name);
            let required = props["required"]
                .as_array()
                .is_some_and(|r| r.iter().any(|x| x == p.name));
            assert_eq!(required, p.required, "{}.{}", c.tag, p.name);
            let text = def.to_string();
            if p.literal_only && p.ty != Type::Action {
                assert!(!text.contains("#/$defs/expr"), "{}.{}", c.tag, p.name);
            }
        }
    }
}

/// Given the schema, when it is generated twice and sent through JSON text and back, then the two are equal and nothing is lost.
#[test]
fn the_schema_is_stable_and_round_trips() {
    let a = json_schema();
    let text = serde_json::to_string_pretty(&a).unwrap_or_default();
    let back: serde_json::Value = serde_json::from_str(&text).unwrap_or_default();
    assert_eq!(a, back);
    assert_eq!(a, json_schema());
}

/// Given the schema as compact JSON, as a host ships it and a model's tool definition holds it, when its size is measured, then it is under 256 KB. The pretty file written for people is larger.
#[test]
fn the_schema_stays_under_its_size_budget() {
    let text = serde_json::to_string(&json_schema()).unwrap_or_default();
    assert!(text.len() < 256 * 1024, "{} bytes", text.len());
}

/// Given the schema, when it is read, then it closes every component's props (`additionalProperties` false), so a prop that does not exist fails schema validation and not only the validator.
#[test]
fn the_schema_closes_each_components_props() {
    let s = json_schema();
    for c in COMPONENTS {
        let props = &s["$defs"][c.tag]["properties"]["props"];
        assert_eq!(props["additionalProperties"], false, "{}", c.tag);
    }
}

/// Given the schema as text, when the icon list and the inline tag list are looked for, then each is written once, under `$defs/icon` and `$defs/inline`, and referred to from the props that take them.
#[test]
fn the_icon_and_inline_lists_are_written_once() {
    let s = json_schema();
    let text = serde_json::to_string(&s).unwrap_or_default();
    assert_eq!(text.matches("\"trash-can\"").count(), 1);
    assert!(text.contains("#/$defs/icon"));
    assert!(text.contains("#/$defs/inline"));
    let inline = s["$defs"]["inline"].to_string();
    for tag in INLINE_TAGS {
        assert!(inline.contains(tag), "{tag}");
    }
}

/// Given every icon name of the catalog, when `$defs/icon` is read, then it holds exactly that set, in the same order, with no name twice.
#[test]
fn the_schemas_icon_list_is_the_catalogs() {
    let s = json_schema();
    let listed: Vec<&str> = s["$defs"]["icon"]["enum"]
        .as_array()
        .map(|a| a.iter().filter_map(|v| v.as_str()).collect())
        .unwrap_or_default();
    assert_eq!(listed, icons());
    let distinct: BTreeSet<&str> = listed.iter().copied().collect();
    assert_eq!(distinct.len(), listed.len());
}

/// Given the common icons the guide lists, when each is looked up in `$defs/icon`, then every one is there, so the guide never teaches a name the schema refuses.
#[test]
fn every_common_icon_is_in_the_schema() {
    let text = json_schema()["$defs"]["icon"].to_string();
    for name in COMMON_ICONS {
        assert!(text.contains(&format!("\"{name}\"")), "{name}");
    }
}

/// Given the guide built with the six corpus examples, when it is read, then it names every component, every function signature, every action and every example, in plain text with no markup of its own.
#[test]
fn the_guide_names_everything_an_author_can_write() {
    let g = full_guide();
    for c in COMPONENTS {
        assert!(g.contains(&format!("<{}>", c.tag)), "{}", c.tag);
        for p in c.props {
            assert!(g.contains(p.name), "{}.{}", c.tag, p.name);
        }
    }
    for f in views_expr::FUNCTIONS {
        assert!(g.contains(f.1), "{}", f.0);
    }
    for a in views_runtime::ACTIONS {
        assert!(g.contains(a.1), "{}", a.0);
    }
    for e in GUIDE_EXAMPLES {
        assert!(g.contains(&format!("### {e}")), "{e}");
    }
}

/// Given the six examples quoted in the guide, when each is checked by the validator, then none has an error: the guide never teaches a view the engine refuses.
#[test]
fn every_example_in_the_guide_validates() {
    for n in GUIDE_EXAMPLES {
        let path = root().join("corpus").join(format!("{n}.view"));
        let src = fs::read_to_string(path).unwrap_or_default();
        assert!(!src.is_empty(), "{n}");
        let r = check(&src);
        assert!(r.ok, "{n}: {:?}", r.diagnostics);
    }
}

/// Given the guide, when it is built twice, then the two texts are the same byte for byte, and it has no tab and no line ending in a space.
#[test]
fn the_guide_is_stable_and_clean() {
    let g = full_guide();
    assert_eq!(g, full_guide());
    assert!(!g.contains('\t'));
    assert!(g.lines().all(|l| !l.ends_with(' ')));
}

/// Given every component, when the short form is read, then each still has its tag and every required prop, so the short form drops words and examples, never a rule.
#[test]
fn the_short_form_keeps_every_rule() {
    let short = authoring_guide(&[]);
    for c in COMPONENTS {
        assert!(short.contains(&format!("<{}>", c.tag)), "{}", c.tag);
        for p in c.props.iter().filter(|p| p.required) {
            assert!(short.contains(p.name), "{}.{}", c.tag, p.name);
        }
    }
}
