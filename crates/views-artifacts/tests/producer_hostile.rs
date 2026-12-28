// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Streamed and whole tool calls on hostile input: keys named twice, inputs past every limit,
//! deep nesting, junk after the input, random fragments. Nothing panics, memory stays bounded,
//! and a preview never shows what finishing would not store.

use serde_json::json;
use views_artifacts::{
    ArtifactStore, CREATE, CallState, Cancel, MemoryStore, ToolStream, UPDATE, ViewProducer,
    ViewTools,
};
use views_ir::{Edit, Limits, apply_edits_prefix};

const VIEW: &str = "<View version=\"0.1\"><Text>aa b c</Text></View>";

fn with_view() -> (ViewProducer, MemoryStore) {
    let views = ViewProducer::default();
    let mut store = MemoryStore::default();
    let made = views.handle(
        &mut store,
        CREATE,
        &json!({"title": "T", "source": VIEW}).to_string(),
    );
    assert!(made.contains("view_1"), "{made}");
    (views, store)
}

fn streamed(views: &ViewProducer, store: &mut MemoryStore, tool: &str, input: &str) -> ToolStream {
    let mut call = views.begin(tool).unwrap();
    for c in input.chars() {
        call.push(&c.to_string());
        let _ = views.preview(store, &mut call);
    }
    views.finish(store, &mut call);
    call
}

#[test]
fn a_key_named_twice_is_refused_whole_or_streamed() {
    let cases = [
        (
            CREATE,
            r#"{"title": "T", "source": "<View/>", "source": "<View/>"}"#,
            "source",
        ),
        (
            UPDATE,
            r#"{"id": "view_1", "edits": [], "id": "view_2"}"#,
            "id",
        ),
        (
            UPDATE,
            r#"{"id": "view_1", "edits": [{"find": "b", "replace": "x"}], "edits": []}"#,
            "edits",
        ),
        (
            UPDATE,
            r#"{"id": "view_1", "edits": [{"find": "b", "replace": "x"}, {"find": "c", "replace": "y", "find": "a"}]}"#,
            "edits[1].find",
        ),
    ];
    for (tool, input, field) in cases {
        let (views, mut store) = with_view();
        let r = views.call(&mut store, tool, input);
        assert_eq!(
            (r.error, r.field.as_deref()),
            (Some("invalid_input"), Some(field))
        );
        let mut call = streamed(&views, &mut store, tool, input);
        assert_eq!(call.result().unwrap().field.as_deref(), Some(field));
        let p = views.preview(&store, &mut call);
        assert_eq!(p.error, Some("invalid_input"));
        // Nothing was stored, and the preview shows the stored view, or nothing.
        assert_eq!(store.latest("view_1").unwrap().version, 1);
        let shown = if tool == CREATE { "" } else { VIEW };
        assert_eq!(p.source, shown);
    }
}

#[test]
fn an_input_past_its_bytes_is_dropped_and_refused() {
    let tools = ViewTools::new(Limits::default().with_max_source(1024), Default::default());
    let views = ViewProducer::new(tools);
    let mut store = MemoryStore::default();
    let mut call = views.begin(CREATE).unwrap();
    call.push(r#"{"title": "T", "source": ""#);
    let mut cuts = 0;
    for _ in 0..200 {
        let p = call.push(&"\\u0041".repeat(100));
        cuts += usize::from(p.cut);
    }
    assert_eq!(cuts, 1, "said once");
    let p = views.preview(&store, &mut call);
    assert!(p.cut && p.source.len() <= 1024);
    let r = views.finish(&mut store, &mut call);
    assert_eq!(r.error, Some("invalid_input"));
    assert!(r.message.unwrap().contains("over"));
    assert!(store.list().is_empty());
    // Whole, the same input is refused before it is read.
    let big = format!(r#"{{"title": "T", "source": "{}"}}"#, "a".repeat(80_000));
    let r = views.call(&mut store, CREATE, &big);
    assert!(r.message.unwrap().contains("over"));
}

#[test]
fn a_source_past_the_limit_says_it_was_cut() {
    let tools = ViewTools::new(Limits::default().with_max_source(64), Default::default());
    let views = ViewProducer::new(tools);
    let mut store = MemoryStore::default();
    let mut call = views.begin(CREATE).unwrap();
    let first = call.push(&format!(r#"{{"title": "T", "source": "{}"#, "x".repeat(60)));
    assert!(!first.cut);
    let p = call.push("yyyyyyyy");
    assert!(p.cut && p.appended == "yyyy", "{p:?}");
    assert!(!call.push("zz\"}").cut);
    assert!(views.preview(&store, &mut call).cut);
    let r = views.finish(&mut store, &mut call);
    assert_eq!(r.field.as_deref(), Some("source"));
}

#[test]
fn junk_after_the_input_is_refused_and_not_kept() {
    let (views, mut store) = with_view();
    let input = json!({"title": "T", "source": VIEW}).to_string();
    let mut call = views.begin(CREATE).unwrap();
    call.push(&input);
    call.push("  \n");
    assert!(views.finish(&mut store, &mut call).ok);
    let mut call = views.begin(CREATE).unwrap();
    call.push(&format!("{input} "));
    for _ in 0..1000 {
        call.push(&"junk".repeat(1000));
    }
    let r = views.finish(&mut store, &mut call);
    assert_eq!(r.error, Some("invalid_input"));
    // Only JSON whitespace may follow, as when the input comes whole.
    let mut call = views.begin(CREATE).unwrap();
    call.push(&format!("{input}\u{a0}"));
    assert_eq!(
        views.finish(&mut store, &mut call).error,
        Some("invalid_input")
    );
    assert_eq!(store.list().len(), 2);
}

#[test]
fn deep_nesting_and_huge_strings_never_fail() {
    let (views, mut store) = with_view();
    let mb = 1 << 20;
    for (tool, input) in [
        (CREATE, "[".repeat(mb)),
        (
            UPDATE,
            format!(r#"{{"edits": {}"#, "[{\"find\":".repeat(mb / 10)),
        ),
        (
            CREATE,
            format!(
                r#"{{"x": "{}", "source": "{}"#,
                "q".repeat(mb),
                "😀".repeat(mb / 4)
            ),
        ),
        (
            UPDATE,
            format!(r#"{{"{}": 1, "id": "view_1"}}"#, "k".repeat(mb)),
        ),
    ] {
        let r = views.call(&mut store, tool, &input);
        assert_eq!(r.error, Some("invalid_input"), "{tool}");
        let mut call = views.begin(tool).unwrap();
        for piece in input.as_bytes().chunks(4096) {
            call.push(std::str::from_utf8(piece).unwrap_or("x"));
        }
        let _ = views.preview(&store, &mut call);
        assert_eq!(
            views.finish(&mut store, &mut call).error,
            Some("invalid_input")
        );
    }
}

/// A seeded generator, so the test stays hermetic and repeatable.
struct Rng(u64);

impl Rng {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }
}

#[test]
fn random_fragments_never_fail() {
    let (views, mut store) = with_view();
    let bits = [
        "{",
        "}",
        "[",
        "]",
        ",",
        ":",
        "\"",
        "\\",
        "\\u",
        "d83d",
        "\\ude00",
        "\"source\"",
        "\"edits\"",
        "\"find\"",
        "\"replace\"",
        "\"id\"",
        "\"view_1\"",
        "\"title\"",
        "b",
        "é",
        "😀",
        " ",
        "\n",
        "0",
    ];
    let mut r = Rng(0x2545_F491_4F6C_DD1D);
    for n in 0..3000 {
        let tool = if n % 2 == 0 { CREATE } else { UPDATE };
        let mut call = views.begin(tool).unwrap();
        for _ in 0..r.below(80) {
            call.push(bits[r.below(bits.len())]);
            let _ = views.preview(&store, &mut call);
        }
        match n % 3 {
            0 => drop(views.cancel(&store, &mut call, Cancel::TimedOut)),
            _ => drop(views.finish(&mut store, &mut call)),
        }
        let p = views.preview(&store, &mut call);
        assert_ne!(p.state, CallState::Streaming);
    }
}

#[test]
fn an_update_preview_applies_each_whole_edit_once_and_matches_the_ir() {
    let (views, mut store) = with_view();
    let edits = [("b", "B"), ("aa", "z"), ("c", "see"), ("see", "")];
    let list: Vec<String> = edits
        .iter()
        .map(|(f, r)| json!({"find": f, "replace": r}).to_string())
        .collect();
    // The id first, as a model writes it.
    let input = format!(r#"{{"id": "view_1", "edits": [{}]}}"#, list.join(", "));
    let mut call = views.begin(UPDATE).unwrap();
    let (mut ids, mut last) = (0, String::new());
    for (at, c) in input.char_indices() {
        let p = call.push(&c.to_string());
        ids += usize::from(p.id);
        let source = views.preview(&store, &mut call).source;
        // The preview is the IR's prefix of the edits whole so far, plus the one in progress.
        let seen: serde_json::Value =
            serde_json::from_str(&close(&input[..=at])).unwrap_or_default();
        let done: Vec<Edit> = seen["edits"]
            .as_array()
            .into_iter()
            .flatten()
            .map_while(|e| Some(Edit::new(e["find"].as_str()?, e["replace"].as_str()?)))
            .collect();
        let (want, _) = apply_edits_prefix(VIEW, &done);
        if !seen.is_null() {
            assert_eq!(source, want, "at {at}");
        }
        // No flicker: a whole find with no replacement yet changes nothing.
        if input[..=at].ends_with("\"replace\":") {
            assert_eq!(source, last);
        }
        last = source;
    }
    assert_eq!(ids, 1);
    assert_eq!(last, "<View version=\"0.1\"><Text>z B </Text></View>");
    assert!(views.finish(&mut store, &mut call).ok);
    let p = views.preview(&store, &mut call);
    assert_eq!((p.version, p.source), (Some(2), last));
}

/// `prefix` closed to whole JSON when it ends right after a value, else empty.
fn close(prefix: &str) -> String {
    for tail in ["}]}", "]}"] {
        let t = format!("{prefix}{tail}");
        if serde_json::from_str::<serde_json::Value>(&t).is_ok() {
            return t;
        }
    }
    String::new()
}

#[test]
fn a_cancel_says_why() {
    let views = ViewProducer::default();
    let store = MemoryStore::default();
    for (why, says) in [
        (Cancel::Stopped, "the person stopped"),
        (Cancel::Broken, "write it again"),
        (Cancel::TimedOut, "smaller steps"),
    ] {
        let mut call = views.begin(CREATE).unwrap();
        let r = views.cancel(&store, &mut call, why);
        assert_eq!(r.error, Some("cancelled"));
        assert!(r.message.unwrap().contains(says));
    }
    assert!(
        views
            .system_prompt(views_artifacts::Guide::Short)
            .contains("broke off")
    );
}

#[test]
fn a_long_key_over_a_large_array_is_read_in_linear_time() {
    // Writing out the path of every element would copy the megabyte key half a million
    // times; the path is only written for the key named twice, and at most 200 bytes of it.
    let (views, mut store) = with_view();
    let key = "k".repeat(1 << 20);
    let input = format!(r#"{{"{key}": [{}0], "{key}": 1}}"#, "0,".repeat(1 << 19));
    let r = views.call(&mut store, UPDATE, &input);
    assert_eq!(r.error, Some("invalid_input"));
    let field = r.field.unwrap();
    assert!(
        field.len() <= 200 && key.starts_with(&field),
        "{}",
        field.len()
    );
    assert!(r.message.unwrap().len() < 1000);
    let mut call = views.begin(UPDATE).unwrap();
    for piece in input.as_bytes().chunks(1 << 16) {
        assert!(!call.push(std::str::from_utf8(piece).unwrap()).cut);
    }
    let r = views.finish(&mut store, &mut call);
    assert!(r.field.unwrap().len() <= 200);
    // A duplicate deep down names its whole path while it is short.
    let input =
        r#"{"edits": [{"find": "b", "replace": "x"}, {"a": {"b": [1, {"c": 1, "c": 2}]}}]}"#;
    let r = views.call(&mut store, UPDATE, input);
    assert_eq!(r.field.as_deref(), Some("edits[1].a.b[1].c"));
}

#[test]
fn a_text_cut_at_the_limit_takes_nothing_after_the_cut() {
    let tools = ViewTools::new(Limits::default().with_max_source(64), Default::default());
    let views = ViewProducer::new(tools);
    let store = MemoryStore::default();
    let mut call = views.begin(CREATE).unwrap();
    call.push(&format!(r#"{{"title": "T", "source": "{}"#, "x".repeat(62)));
    // Two bytes of room: the wide character is cut, and the text ends there.
    let p = call.push("😀");
    assert!(p.cut && p.appended.is_empty());
    let p = call.push("ab");
    assert!(p.appended.is_empty(), "{p:?}");
    let shown = views.preview(&store, &mut call);
    assert_eq!(shown.source, "x".repeat(62));
}

#[test]
fn an_update_preview_past_the_source_limit_is_cut() {
    let tools = ViewTools::new(Limits::default().with_max_source(128), Default::default());
    let views = ViewProducer::new(tools);
    let mut store = MemoryStore::default();
    let made = views.call(
        &mut store,
        CREATE,
        &json!({"title": "T", "source": VIEW}).to_string(),
    );
    assert!(made.ok);
    let long = "y".repeat(100);
    let input = format!(
        r#"{{"id": "view_1", "edits": [{{"find": "b", "replace": "{long}"}}, {{"find": "c", "replace": "{long}"}}]}}"#
    );
    let mut call = views.begin(UPDATE).unwrap();
    call.push(&input[..input.len() - 2]);
    let p = views.preview(&store, &mut call);
    assert!(p.cut && p.source.len() <= 128, "{}", p.source.len());
    call.push(&input[input.len() - 2..]);
    assert_eq!(views.finish(&mut store, &mut call).error, Some("too_large"));
}
