// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! A recorded model stream played through the producer into a store, the way a harness does:
//! tool calls start, their input arrives in pieces cut anywhere (inside escapes and surrogate
//! pairs too), and each call finishes or is cancelled. Other tools and prose pass by.

use std::collections::HashMap;

use serde_json::{Value, json};
use views_artifacts::{
    ArtifactStore, CREATE, CallState, Cancel, GUIDE_EXAMPLE_SOURCES, Guide, MemoryStore, UPDATE,
    ViewProducer, ViewTools,
};
use views_ir::{Artifact, Limits};

const TODO: &str = include_str!("../../../corpus/todo-list.view");
const RECORDED: &str = include_str!("streams/todo.jsonl");

#[test]
fn a_recorded_stream_lands_in_the_store() {
    let views = ViewProducer::default();
    let mut store = MemoryStore::default();
    let mut calls = HashMap::new();
    // The live preview of each call, as the chat app would hold it.
    let mut panes: HashMap<String, Artifact> = HashMap::new();
    let mut results: Vec<(String, Value)> = Vec::new();
    let mut others = 0;

    for line in RECORDED.lines() {
        let ev: Value = serde_json::from_str(line).unwrap();
        let id = ev["id"].as_str().unwrap_or_default().to_string();
        match ev["type"].as_str().unwrap() {
            "tool_start" => match views.begin(ev["name"].as_str().unwrap()) {
                Some(call) => {
                    panes.insert(id.clone(), Artifact::create("", Limits::default()));
                    calls.insert(id, call);
                }
                None => others += 1,
            },
            "input_delta" => {
                let Some(call) = calls.get_mut(&id) else {
                    continue;
                };
                let progress = call.push(ev["delta"].as_str().unwrap());
                let pane = panes.get_mut(&id).unwrap();
                let preview = views.preview(&store, call);
                assert_eq!(preview.state, CallState::Streaming);
                if call.tool() == CREATE {
                    pane.append(&progress.appended);
                    assert_eq!(pane.source(), preview.source);
                    assert!(TODO.starts_with(&preview.source), "{:?}", preview.source);
                    let title = if id == "c4" {
                        "Second"
                    } else {
                        "Café to-do ✓ 😀"
                    };
                    assert!(title.starts_with(&preview.title), "{:?}", preview.title);
                } else if progress.edits || progress.id {
                    pane.replace_source(preview.source.clone());
                }
            }
            "tool_finish" => {
                if let Some(mut call) = calls.remove(&id) {
                    let r = views.finish(&mut store, &mut call);
                    let preview = views.preview(&store, &mut call);
                    assert_eq!((preview.state, preview.error), (CallState::Finished, None));
                    results.push((id, r.to_json()));
                }
            }
            "tool_cancel" => {
                let mut call = calls.remove(&id).unwrap();
                let r = views.cancel(&store, &mut call, Cancel::Stopped);
                let preview = views.preview(&store, &mut call);
                assert_eq!(preview.state, CallState::Cancelled);
                assert_eq!(preview.error, Some("cancelled"));
                if call.tool() == CREATE {
                    assert_eq!((preview.title.as_str(), preview.source.as_str()), ("", ""));
                } else {
                    assert_eq!(preview.source, store.latest("view_1").unwrap().source);
                }
                // Pieces after the end change nothing.
                assert_eq!(call.push("\"}").appended, "");
                assert_eq!(views.finish(&mut store, &mut call), r);
                results.push((id, r.to_json()));
            }
            _ => {}
        }
    }

    assert_eq!(others, 1, "the other tool is not ours");
    let edited = TODO
        .replace("<Heading>To-do</Heading>", "<Heading>Errands</Heading>")
        .replace("What needs doing?", "What needs doing today?");
    assert_eq!(
        results,
        [
            (
                "c1".into(),
                json!({"ok": true, "id": "view_1", "version": 1, "catalog": "0.1"})
            ),
            (
                "c2".into(),
                json!({"ok": true, "id": "view_1", "version": 2, "catalog": "0.1"})
            ),
            (
                "c3".into(),
                json!({"ok": false, "id": "view_1", "version": 2, "catalog": "0.1",
                    "error": "cancelled",
                    "message": "the person stopped the call before it finished; nothing was stored"})
            ),
            (
                "c4".into(),
                json!({"ok": false, "catalog": "0.1", "error": "cancelled",
                    "message": "the person stopped the call before it finished; nothing was stored"})
            ),
        ]
    );
    assert_eq!(store.list().len(), 1);
    let v2 = store.latest("view_1").unwrap();
    assert_eq!((v2.version, v2.title.as_str()), (2, "Café to-do ✓ 😀"));
    assert_eq!(v2.source, edited);
    // The update's live preview reached the stored source before it finished.
    assert_eq!(panes["c2"].source(), edited);
    // The cancelled update's preview had applied its first edit, which was never stored.
    assert!(panes["c3"].source().contains("Weekend errands"));
}

#[test]
fn every_cut_of_a_create_previews_a_prefix() {
    let views = ViewProducer::default();
    let input = json!({"title": "Quote \"q\" é 😀", "source": TODO}).to_string();
    let escaped = serde_json::to_string(&json!({"title": "😀", "source": "a\\b\u{1F600}\n"}))
        .unwrap()
        .replace('😀', "\\ud83d\\ude00");
    let store = MemoryStore::default();
    for text in [input.as_str(), escaped.as_str()] {
        let whole: Value = serde_json::from_str(text).unwrap();
        let source = whole["source"].as_str().unwrap();
        for (cut, _) in text.char_indices() {
            let mut call = views.begin(CREATE).unwrap();
            let a = call.push(&text[..cut]).appended;
            let b = call.push(&text[cut..]).appended;
            assert_eq!(format!("{a}{b}"), source, "cut at {cut}");
            assert!(source.starts_with(&a));
            let title = views.preview(&store, &mut call).title;
            assert_eq!(title, whole["title"].as_str().unwrap());
            let _ = Artifact::create(&a, Limits::default());
        }
    }
}

#[test]
fn handle_takes_and_gives_json_text() {
    let views = ViewProducer::default();
    let mut store = MemoryStore::default();
    let input = json!({"title": "To-do", "source": TODO}).to_string();
    let out: Value = serde_json::from_str(&views.handle(&mut store, CREATE, &input)).unwrap();
    assert_eq!(out["id"], "view_1");
    let bad: Value = serde_json::from_str(&views.handle(&mut store, UPDATE, "{\"id\":")).unwrap();
    assert_eq!(
        (bad["ok"].clone(), bad["error"].clone()),
        (json!(false), json!("invalid_input"))
    );
    let empty: Value = serde_json::from_str(&views.handle(&mut store, UPDATE, "")).unwrap();
    assert_eq!(empty["field"], "id");
    let other: Value = serde_json::from_str(&views.handle(&mut store, "x", "{}")).unwrap();
    assert_eq!(other["error"], "unknown_tool");
    assert!(views.begin("x").is_none() && views.begin(UPDATE).is_some());
}

#[test]
fn a_finish_on_broken_input_stores_nothing() {
    let views = ViewProducer::default();
    let mut store = MemoryStore::default();
    let mut call = views.begin(CREATE).unwrap();
    call.push("{\"title\": \"T\", \"source\": \"<View version=\\\"0.1\\\">");
    let r = views.finish(&mut store, &mut call);
    assert_eq!(r.error, Some("invalid_input"));
    assert!(store.list().is_empty());
    // A refused create draws as a cancelled one, and says why.
    let p = views.preview(&store, &mut call);
    assert_eq!(p.state, CallState::Finished);
    assert_eq!((p.title.as_str(), p.source.as_str()), ("", ""));
    assert_eq!(p.error, Some("invalid_input"));
}

#[test]
fn an_update_preview_stops_at_an_edit_that_does_not_apply() {
    let views = ViewProducer::default();
    let mut store = MemoryStore::default();
    views.handle(
        &mut store,
        CREATE,
        &json!({"title": "T", "source": "<View version=\"0.1\"><Text>aa b</Text></View>"})
            .to_string(),
    );
    let mut call = views.begin(UPDATE).unwrap();
    call.push(r#"{"id": "view_1", "edits": [{"find": "b", "replace": "c"}, {"find": "a", "replace": "x"}, {"find": "c", "rep"#);
    let p = views.preview(&store, &mut call);
    assert_eq!((p.id.as_deref(), p.version), (Some("view_1"), Some(1)));
    assert_eq!(p.source, "<View version=\"0.1\"><Text>aa c</Text></View>");
    let mut unknown = views.begin(UPDATE).unwrap();
    unknown.push(r#"{"id": "view_9", "edits": [{"#);
    assert_eq!(views.preview(&store, &mut unknown).source, "");
    assert_eq!(views.cancel(&store, &mut unknown, Cancel::Broken).id, None);
}

#[test]
fn tool_definitions_are_the_specs() {
    let views = ViewProducer::default();
    let defs = views.tool_definitions();
    let names: Vec<&str> = defs
        .as_array()
        .unwrap()
        .iter()
        .map(|d| d["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, [CREATE, UPDATE]);
    assert_eq!(
        defs[0]["input_schema"]["required"],
        json!(["title", "source"])
    );
    assert!(
        defs[1]["description"]
            .as_str()
            .unwrap()
            .contains("find-and-replace")
    );
}

#[test]
fn the_prompt_picks_its_guide_by_tier_and_size() {
    let views = ViewProducer::default();
    let full = views.system_prompt(Guide::Full);
    let short = views.system_prompt(Guide::Short);
    assert!(full.starts_with("VIEWS\n") && short.starts_with("VIEWS\n"));
    assert!(full.contains("AUTHORING GUIDE") && full.contains("seat-cost-calculator"));
    assert!(short.contains("SHORT AUTHORING GUIDE"));
    for p in [&full, &short] {
        assert!(p.contains("conversation tier") && p.contains("RecommendationCard"));
    }
    assert!(short.len() < views_catalog::SHORT_GUIDE_BUDGET + 4096);
    assert!(full.len() < views_catalog::GUIDE_BUDGET + 4096);
    assert_eq!(views.system_prompt(Guide::Fit(full.len())), full);
    assert_eq!(views.system_prompt(Guide::Fit(full.len() - 1)), short);
    let base = ViewProducer::new(ViewTools::default().with_tier(views_catalog::Tier::Base));
    assert!(
        !base
            .system_prompt(Guide::Short)
            .contains("RecommendationCard")
    );
}

#[test]
fn the_built_in_examples_are_the_corpus_views() {
    let names: Vec<&str> = GUIDE_EXAMPLE_SOURCES.iter().map(|(n, _)| *n).collect();
    assert_eq!(names, views_catalog::GUIDE_EXAMPLES);
}
