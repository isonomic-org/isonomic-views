// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Catalog, validator, guide and schema tests for the layout containers: the `View` root,
//! `Row`, `Col`, `Grid`, `Card`, `Tabs` and `Tab`.

use std::rc::Rc;

use serde_json::Value as Json;
use views_catalog::{authoring_guide, check, component, json_schema, parse_class};
use views_ir::{Doc, Limits, Severity};
use views_runtime::{DenyAll, MemoryStore, Runtime, Value};

fn codes(src: &str) -> Vec<String> {
    check(src).diagnostics.into_iter().map(|d| d.code).collect()
}

fn view(body: &str) -> String {
    format!(r#"<View version="0.1" local={{{{ t: "a", w: true }}}}>{body}</View>"#)
}

fn clean(src: &str) {
    let r = check(src);
    assert!(
        r.ok && r.diagnostics.is_empty(),
        "{src}: {:?}",
        r.diagnostics
    );
}

/// The props of `tag` in the tree-form schema.
fn schema_props(tag: &str) -> Json {
    json_schema()["$defs"][tag]["properties"]["props"]["properties"].clone()
}

/// Given a `View` root, a `Col` root and a `View` inside a `View`,
/// when each is checked, then the first is clean, the second is `root-not-view` and the
/// third is `nested-view`.
#[test]
fn the_root_must_be_one_view() {
    clean(&view("<Text>x</Text>"));
    assert!(codes("<Col><Text>x</Text></Col>").contains(&"root-not-view".into()));
    assert!(codes(&view("<View version=\"0.1\"></View>")).contains(&"nested-view".into()));
}

/// Given the generated
/// guide and schema, when `View` is looked up, then the guide lists its five props with their
/// documented text and the schema has the same five props.
#[test]
fn the_guide_and_schema_describe_the_root() {
    let g = authoring_guide(&[]);
    assert!(g.contains("<View>"), "the guide lists View");
    for doc in [
        "Catalog version this view targets",
        "Name of the view for the host and assistive technology",
        "Starting per-viewer state, not saved",
        "Starting shared state, saved with the view",
        "Runs once when the view is first shown",
    ] {
        assert!(g.contains(doc), "guide is missing {doc:?}");
    }
    let props = schema_props("View");
    for p in ["version", "title", "local", "shared", "onLoad"] {
        assert!(props.get(p).is_some(), "schema is missing View {p}");
    }
}

/// Given `local` and `shared` records, when the view is
/// checked and a runtime starts it, then it is clean and the runtime holds both records.
#[test]
fn local_and_shared_are_starting_records() {
    let src = r#"<View version="0.1" local={{ tab: "a" }} shared={{ total: 3 }}><Text>{local.tab}</Text></View>"#;
    clean(src);
    let rt = Runtime::new(
        Doc::parse(src, &Limits::default()),
        Rc::new(DenyAll),
        MemoryStore::handle(),
        Limits::default(),
    );
    assert_eq!(rt.get(&["local".into(), "tab".into()]), Value::str("a"));
    assert_eq!(rt.get(&["shared".into(), "total".into()]), Value::Num(3.0));
}

/// Given `onLoad` with a `call` and no `confirm` before it, when
/// checked, then it is `bad-action`; with a `set` only, then it is clean.
#[test]
fn on_load_refuses_an_unconfirmed_call() {
    let bad = r#"<View version="0.1" local={{ r: 0 }} onLoad={call("save", {}, local.r)}><Text>x</Text></View>"#;
    assert!(
        codes(bad).contains(&"bad-action".into()),
        "{:?}",
        codes(bad)
    );
    clean(r#"<View version="0.1" local={{ n: 0 }} onLoad={set(local.n, 1)}><Text>x</Text></View>"#);
}

/// Given `title` as text, when checked, then it is clean, and the
/// catalog types `View title` as text.
#[test]
fn title_is_plain_text() {
    clean(r#"<View version="0.1" title="Budget"><Text>x</Text></View>"#);
    let p = component("View")
        .and_then(|c| c.prop("title"))
        .expect("title");
    assert_eq!(p.ty.describe(), "text");
}

/// Given no version, version 0.2, and a version from an
/// expression, when checked, then they are a `missing-version` warning, an
/// `unsupported-version` error and `literal-required`.
#[test]
fn the_version_is_a_literal_this_host_supports() {
    let r = check(r#"<View><Text>x</Text></View>"#);
    let d = r.diagnostics.iter().find(|d| d.code == "missing-version");
    assert_eq!(d.map(|d| d.severity), Some(Severity::Warning));
    let r = check(r#"<View version="0.2"><Text>x</Text></View>"#);
    let d = r
        .diagnostics
        .iter()
        .find(|d| d.code == "unsupported-version");
    assert_eq!(d.map(|d| d.severity), Some(Severity::Error));
    assert!(
        codes(r#"<View version={"0.1"}><Text>x</Text></View>"#)
            .contains(&"literal-required".into())
    );
}

/// Given forty generated version strings, when each is checked,
/// then only "0.1" passes without a version diagnostic.
#[test]
fn only_the_supported_version_passes() {
    let mut seed = 7u32;
    let mut next = || {
        seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        (seed >> 16) % 10
    };
    for _ in 0..40 {
        let v = format!("{}.{}", next() % 2, next());
        let src = format!(r#"<View version="{v}"><Text>x</Text></View>"#);
        let bad = codes(&src).iter().any(|c| c.ends_with("version"));
        assert_eq!(bad, v != "0.1", "version {v}");
    }
}

const ALIGNS: [&str; 4] = ["start", "center", "end", "stretch"];
const JUSTIFIES: [&str; 4] = ["start", "center", "end", "between"];

/// Given every
/// `align` and `justify` value on `Row` and `Col`, when checked, then all sixteen pairs on each
/// are clean, and a word outside the lists is `bad-value` with a hint.
#[test]
fn every_align_and_justify_value_is_accepted() {
    for tag in ["Row", "Col"] {
        for a in ALIGNS {
            for j in JUSTIFIES {
                clean(&view(&format!(
                    "<{tag} align=\"{a}\" justify=\"{j}\"><Text>x</Text></{tag}>"
                )));
            }
        }
        for bad in ["middle", "left", "around", ""] {
            let r = check(&view(&format!(
                "<{tag} align=\"{bad}\"><Text>x</Text></{tag}>"
            )));
            let d = r.diagnostics.iter().find(|d| d.code == "bad-value");
            assert!(d.is_some(), "{tag} align={bad:?}: {:?}", r.diagnostics);
        }
    }
}

/// Given `Row wrap`, `wrap={local.w}` and `wrap="yes"`, when
/// checked, then the first two are clean and the third is `bad-value`.
#[test]
fn wrap_is_a_boolean() {
    clean(&view("<Row wrap><Text>x</Text></Row>"));
    clean(&view("<Row wrap={local.w}><Text>x</Text></Row>"));
    assert!(codes(&view("<Row wrap=\"yes\"><Text>x</Text></Row>")).contains(&"bad-value".into()));
}

/// Given `class="gap-2 gap-4"` and `class="p-2 px-4"`, when
/// checked, then both are clean: a repeated group is not an error (the last value wins).
#[test]
fn a_repeated_class_group_is_not_an_error() {
    clean(&view("<Row class=\"gap-2 gap-4\"><Text>x</Text></Row>"));
    clean(&view("<Col class=\"p-2 px-4\"><Text>x</Text></Col>"));
}

/// Given the catalog, when `Grid` is looked up, then it has a `min`
/// prop (a size step) and `Grid min="48"` is clean.
#[test]
fn grid_has_a_minimum_column_width() {
    assert!(component("Grid").and_then(|c| c.prop("min")).is_some());
    clean(&view("<Grid min=\"48\"><Text>x</Text></Grid>"));
}

/// Given `row-span-2`, when parsed as a class, then it is a utility,
/// not a bad word, and a cell with it is clean.
#[test]
fn row_span_is_a_class() {
    let (_, bad) = parse_class("row-span-2");
    assert!(bad.is_empty(), "{bad:?}");
    clean(&view("<Grid><Text class=\"row-span-2\">x</Text></Grid>"));
}

/// Given a `Card` with `title`, `description`
/// and any children, when checked, then it is clean and both props are text.
#[test]
fn a_card_takes_a_title_a_line_and_any_children() {
    clean(&view(
        "<Card title=\"Plan\" description=\"Monthly\"><Text>x</Text><Button>Go</Button></Card>",
    ));
    let c = component("Card").expect("Card");
    for p in ["title", "description"] {
        assert_eq!(
            c.prop(p).map(|p| p.ty.describe()),
            Some("text".into()),
            "{p}"
        );
    }
}

/// Given a `Text` directly in `Tabs`, a `Tab` outside
/// `Tabs` and a `Tab` with no `label`, when checked, then they are `invalid-child`,
/// `misplaced` and `missing-prop`.
#[test]
fn tabs_hold_labelled_tabs_only() {
    clean(&view("<Tabs><Tab label=\"A\"><Text>a</Text></Tab></Tabs>"));
    assert!(codes(&view("<Tabs><Text>a</Text></Tabs>")).contains(&"invalid-child".into()));
    assert!(codes(&view("<Tab label=\"A\"><Text>a</Text></Tab>")).contains(&"misplaced".into()));
    assert!(
        codes(&view("<Tabs><Tab><Text>a</Text></Tab></Tabs>")).contains(&"missing-prop".into())
    );
}

/// Given `Tabs bind={local.t}` and tabs with and without
/// `value`, when checked, then it is clean; `bind` to a constant is `bad-bind`.
#[test]
fn tabs_bind_to_a_state_path() {
    clean(&view(
        "<Tabs bind={local.t}><Tab label=\"A\" value=\"a\"><Text>a</Text></Tab><Tab label=\"B\"><Text>b</Text></Tab></Tabs>",
    ));
    let c = codes(&view(
        "<Tabs bind={\"a\"}><Tab label=\"A\"><Text>a</Text></Tab></Tabs>",
    ));
    assert!(c.contains(&"bad-bind".into()), "{c:?}");
}

/// Given `Tabs onChange` with `set(local.t, event)` and with an
/// unknown action, when checked, then the first is clean and the second is `bad-action`.
#[test]
fn on_change_takes_actions() {
    clean(&view(
        "<Tabs onChange={set(local.t, event)}><Tab label=\"A\"><Text>a</Text></Tab></Tabs>",
    ));
    let c = codes(&view(
        "<Tabs onChange={explode(local.t)}><Tab label=\"A\"><Text>a</Text></Tab></Tabs>",
    ));
    assert!(c.contains(&"bad-action".into()), "{c:?}");
}

/// Given a row of two texts, when the source is parsed again with a
/// third text appended to the row, then the first two keep their node IDs and the row its ID.
#[test]
fn a_row_that_gains_a_child_keeps_its_earlier_nodes() {
    let lim = Limits::default();
    let before = view("<Row><Text>a</Text><Text>b</Text></Row>");
    let after = view("<Row><Text>a</Text><Text>b</Text><Text>c</Text></Row>");
    let doc = Doc::parse(&before, &lim);
    let (next, patches) = doc.reparse(&after, &lim);
    let ids = |d: &Doc, tag: &str| -> Vec<_> {
        d.preorder()
            .into_iter()
            .filter(|id| d.nodes[id].is(tag))
            .collect()
    };
    assert_eq!(ids(&doc, "Row"), ids(&next, "Row"));
    assert_eq!(ids(&doc, "Text")[..], ids(&next, "Text")[..2]);
    assert!(!patches.is_empty());
}
