// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

use serde_json::{Value, json};
use views_artifacts::{
    ArtifactStore, CREATE, Caps, MAX_EDITS, MemoryStore, StoreError, Stored, Summary, UPDATE,
    ViewTools,
};
use views_ir::Limits;

const HELLO: &str = "<View version=\"0.1\"><Text>Hello</Text></View>";

fn create(tools: &ViewTools, store: &mut MemoryStore, source: &str) -> Value {
    tools
        .call(
            store,
            CREATE,
            &json!({ "title": "Greeting", "source": source }),
        )
        .to_json()
}

fn update(tools: &ViewTools, store: &mut MemoryStore, id: &str, edits: Value) -> Value {
    tools
        .call(store, UPDATE, &json!({ "id": id, "edits": edits }))
        .to_json()
}

#[test]
fn create_stores_version_one() {
    let (tools, mut store) = (ViewTools::default(), MemoryStore::default());
    let r = create(&tools, &mut store, HELLO);
    assert_eq!(
        r,
        json!({ "ok": true, "id": "view_1", "version": 1, "catalog": "0.1" })
    );
    let s = store.get("view_1", 1).unwrap();
    assert_eq!(
        (s.title.as_str(), s.source.as_str(), s.ok),
        ("Greeting", HELLO, true)
    );
}

#[test]
fn update_stores_the_next_version_and_keeps_the_old_one() {
    let (tools, mut store) = (ViewTools::default(), MemoryStore::default());
    create(&tools, &mut store, HELLO);
    let r = update(
        &tools,
        &mut store,
        "view_1",
        json!([{ "find": "Hello", "replace": "Hi" }]),
    );
    assert_eq!(r["ok"], true);
    assert_eq!(r["version"], 2);
    assert_eq!(
        store.latest("view_1").unwrap().source,
        HELLO.replace("Hello", "Hi")
    );
    assert_eq!(store.get("view_1", 1).unwrap().source, HELLO);
    assert!(store.get("view_1", 3).is_none());
    assert!(store.get("view_1", 0).is_none());
}

#[test]
fn a_view_with_errors_is_still_stored_with_diagnostics() {
    let (tools, mut store) = (ViewTools::default(), MemoryStore::default());
    let r = create(
        &tools,
        &mut store,
        "<View version=\"0.1\"><Frob>x</Frob><Slider maxx={3} /></View>",
    );
    assert_eq!(r["ok"], false);
    assert_eq!(r["id"], "view_1");
    assert!(r.get("error").is_none());
    let codes: Vec<&str> = r["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| d["code"].as_str().unwrap())
        .collect();
    assert!(codes.contains(&"unknown-component"), "{codes:?}");
    assert!(r["diagnostics"][0]["span"]["start"].is_number());
    assert!(!store.latest("view_1").unwrap().ok);
}

#[test]
fn a_repair_clears_the_error() {
    let (tools, mut store) = (ViewTools::default(), MemoryStore::default());
    let bad = "<View version=\"0.1\"><Frob>x</Frob></View>";
    assert_eq!(create(&tools, &mut store, bad)["ok"], false);
    let r = update(
        &tools,
        &mut store,
        "view_1",
        json!([{ "find": "<Frob>x</Frob>", "replace": "<Text>x</Text>" }]),
    );
    assert_eq!(r["ok"], true, "{r}");
    assert!(store.latest("view_1").unwrap().ok);
}

#[test]
fn failed_edits_change_nothing_and_name_the_edit() {
    let (tools, mut store) = (ViewTools::default(), MemoryStore::default());
    create(
        &tools,
        &mut store,
        "<View version=\"0.1\"><Text>aa</Text><Text>aa</Text></View>",
    );
    let r = update(
        &tools,
        &mut store,
        "view_1",
        json!([
            { "find": "View", "replace": "View" },
            { "find": "zzz", "replace": "y" }
        ]),
    );
    assert_eq!(r["error"], "ambiguous");
    assert_eq!(r["index"], 0);
    assert_eq!(r["count"], 2);
    assert_eq!(r["version"], 1);
    let r = update(
        &tools,
        &mut store,
        "view_1",
        json!([
            { "find": "<View", "replace": "<View" },
            { "find": "zzz", "replace": "y" }
        ]),
    );
    assert_eq!(
        (r["error"].as_str(), r["index"].as_u64()),
        (Some("not_found"), Some(1))
    );
    assert_eq!(store.list()[0].version, 1);
}

#[test]
fn edits_apply_in_order() {
    let (tools, mut store) = (ViewTools::default(), MemoryStore::default());
    create(&tools, &mut store, HELLO);
    let r = update(
        &tools,
        &mut store,
        "view_1",
        json!([
            { "find": "Hello", "replace": "One" },
            { "find": "One", "replace": "Two" }
        ]),
    );
    assert_eq!(r["ok"], true);
    assert!(
        store
            .latest("view_1")
            .unwrap()
            .source
            .contains("<Text>Two</Text>")
    );
}

#[test]
fn unknown_views_and_tools_are_refused() {
    let (tools, mut store) = (ViewTools::default(), MemoryStore::default());
    let r = update(
        &tools,
        &mut store,
        "view_9",
        json!([{ "find": "a", "replace": "b" }]),
    );
    assert_eq!(r["error"], "unknown_artifact");
    let r = tools.call(&mut store, "view_delete", &json!({})).to_json();
    assert_eq!(r["error"], "unknown_tool");
    assert!(store.list().is_empty());
}

#[test]
fn inputs_are_closed_and_bounded() {
    let tools = ViewTools::new(Limits::default().with_max_source(64), Caps::default());
    let mut store = MemoryStore::default();
    let cases = [
        (CREATE, json!({ "title": "t" }), "source"),
        (CREATE, json!({ "title": "t", "source": "" }), "source"),
        (
            CREATE,
            json!({ "title": "t", "source": "x".repeat(65) }),
            "source",
        ),
        (CREATE, json!({ "title": "  ", "source": HELLO }), "title"),
        (CREATE, json!({ "title": "a\nb", "source": HELLO }), "title"),
        (
            CREATE,
            json!({ "title": "é".repeat(121), "source": HELLO }),
            "title",
        ),
        (
            CREATE,
            json!({ "title": "t", "source": HELLO, "zone": "panel" }),
            "zone",
        ),
        (CREATE, json!("text"), ""),
        (UPDATE, json!({ "id": "view_1", "edits": [] }), "edits"),
        (UPDATE, json!({ "id": "view_1", "edits": {} }), "edits"),
        (
            UPDATE,
            json!({ "id": "view_1", "edits": [{ "find": "", "replace": "" }] }),
            "edits[0].find",
        ),
        (
            UPDATE,
            json!({ "id": "view_1", "edits": [{ "find": "a" }] }),
            "edits[0].replace",
        ),
        (
            UPDATE,
            json!({ "id": "view_1", "edits": [{ "find": "a", "replace": 1 }] }),
            "edits[0].replace",
        ),
        (
            UPDATE,
            json!({ "id": "view_1", "edits": [{ "find": "a", "replace": "b", "all": true }] }),
            "edits[0].all",
        ),
        (
            UPDATE,
            json!({ "id": "x".repeat(65), "edits": [{ "find": "a", "replace": "b" }] }),
            "id",
        ),
    ];
    for (tool, input, field) in cases {
        let r = tools.call(&mut store, tool, &input).to_json();
        assert_eq!(r["error"], "invalid_input", "{input}");
        assert_eq!(r["field"], field, "{input}");
        assert!(r["message"].as_str().is_some_and(|m| !m.is_empty()));
    }
    let many: Vec<Value> = (0..=MAX_EDITS)
        .map(|_| json!({ "find": "a", "replace": "b" }))
        .collect();
    let r = tools
        .call(&mut store, UPDATE, &json!({ "id": "v", "edits": many }))
        .to_json();
    assert_eq!(r["field"], "edits");
    assert!(store.list().is_empty());
}

#[test]
fn an_edit_that_grows_past_the_limit_is_refused() {
    let tools = ViewTools::new(Limits::default().with_max_source(64), Caps::default());
    let mut store = MemoryStore::default();
    create(&tools, &mut store, HELLO);
    let r = update(
        &tools,
        &mut store,
        "view_1",
        json!([{ "find": "Hello", "replace": "x".repeat(60) }]),
    );
    assert_eq!(r["error"], "too_large");
    assert_eq!(r["version"], 1);
}

#[test]
fn caps_hold() {
    let tools = ViewTools::new(
        Limits::default(),
        Caps::default().with_max_views(2).with_max_versions(3),
    );
    let mut store = MemoryStore::default();
    create(&tools, &mut store, HELLO);
    create(&tools, &mut store, HELLO);
    assert_eq!(create(&tools, &mut store, HELLO)["error"], "too_many_views");
    for word in ["A", "B"] {
        let latest = store.latest("view_1").unwrap().source;
        let at = if latest.contains("Hello") {
            "Hello"
        } else {
            "A"
        };
        let r = update(
            &tools,
            &mut store,
            "view_1",
            json!([{ "find": at, "replace": word }]),
        );
        assert_eq!(r["ok"], true, "{r}");
    }
    let r = update(
        &tools,
        &mut store,
        "view_1",
        json!([{ "find": "B", "replace": "C" }]),
    );
    assert_eq!(
        (r["error"].as_str(), r["version"].as_u64()),
        (Some("too_many_versions"), Some(3))
    );
}

#[test]
fn summaries_read_plainly() {
    let (tools, mut store) = (ViewTools::default(), MemoryStore::default());
    let r = tools.call(
        &mut store,
        CREATE,
        &json!({ "title": "t", "source": HELLO }),
    );
    assert_eq!(r.summary(), "Stored view_1 version 1.");
    let r = tools.call(
        &mut store,
        CREATE,
        &json!({ "title": "t", "source": "<View version=\"0.1\"><Frob/></View>" }),
    );
    assert_eq!(r.summary(), "Stored view_2 version 1 with 1 error.");
    let r = tools.call(
        &mut store,
        UPDATE,
        &json!({ "id": "nope", "edits": [{ "find": "a", "replace": "b" }] }),
    );
    assert_eq!(r.summary(), "Nothing stored: no view has the id \"nope\".");
}

#[test]
fn specs_are_closed_and_bounded() {
    let specs = ViewTools::default().specs();
    let names: Vec<&str> = specs.iter().map(|s| s.name).collect();
    assert_eq!(names, [CREATE, UPDATE]);
    for s in &specs {
        assert_eq!(s.input_schema["additionalProperties"], false);
        assert!(s.description.len() <= 400);
        walk_strings(&s.input_schema);
    }
    assert_eq!(
        specs[0].input_schema["properties"]["source"]["maxLength"],
        Limits::default().max_source
    );
}

/// Every string in a schema has a maximum length and every list a maximum count.
fn walk_strings(v: &Value) {
    match v.get("type").and_then(Value::as_str) {
        Some("string") => assert!(v["maxLength"].is_number(), "{v}"),
        Some("array") => {
            assert!(v["maxItems"].is_number(), "{v}");
            walk_strings(&v["items"]);
        }
        Some("object") => {
            assert_eq!(v["additionalProperties"], false, "{v}");
            for p in v["properties"].as_object().unwrap().values() {
                walk_strings(p);
            }
        }
        _ => {}
    }
}

/// A store that refuses every write, as a full or failing host store would.
struct Refusing;

impl ArtifactStore for Refusing {
    fn create(&mut self, _: &str, _: &str, _: bool) -> Result<String, StoreError> {
        Err(StoreError::Unavailable {
            message: "full".into(),
        })
    }
    fn push(&mut self, id: &str, _: u64, _: &str, _: bool) -> Result<(), StoreError> {
        Err(StoreError::Conflict {
            id: id.into(),
            newest: 5,
        })
    }
    fn latest(&self, id: &str) -> Option<Stored> {
        Some(Stored::new(id, 4, "t", HELLO, true))
    }
    fn get(&self, _: &str, _: u64) -> Option<Stored> {
        None
    }
    fn list(&self) -> Vec<Summary> {
        Vec::new()
    }
}

#[test]
fn store_failures_reach_the_model() {
    let tools = ViewTools::default();
    let r = tools
        .call(
            &mut Refusing,
            CREATE,
            &json!({ "title": "t", "source": HELLO }),
        )
        .to_json();
    assert_eq!(r["error"], "unavailable");
    let r = tools
        .call(
            &mut Refusing,
            UPDATE,
            &json!({ "id": "v", "edits": [{ "find": "Hello", "replace": "Hi" }] }),
        )
        .to_json();
    assert_eq!(r["error"], "conflict");
    assert!(r["message"].as_str().unwrap().contains("version 5"));
}
