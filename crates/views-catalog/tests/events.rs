// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Checks on the events that need no press on a button: `onLoad`, `onSubmit` and `Timer`.

use views_catalog::check;

fn codes(src: &str) -> Vec<String> {
    check(src).diagnostics.into_iter().map(|d| d.code).collect()
}

#[test]
fn load_and_submit_events_are_checked() {
    let view = |load: &str, body: &str| {
        format!(
            r#"<View version="0.1" local={{{{ rows: null, q: "", n: 0 }}}} onLoad={{{load}}}>{body}</View>"#
        )
    };
    let fields = r#"<TextField bind={local.q} onSubmit={query("find", {q: event}, local.rows)} /><TextArea bind={local.q} onSubmit={set(local.q, "")} /><NumberInput bind={local.n} onSubmit={set(local.n, event + 1)} />"#;
    for load in [
        r#"query("orders", local.rows); notify("Loaded")"#,
        r#"confirm("Refresh the cache?"); call("refresh"); open("orders:1")"#,
    ] {
        let got = codes(&view(load, fields));
        assert!(got.is_empty(), "{load}: {got:?}");
    }
    for load in [
        r#"call("refresh")"#,
        r#"open("orders:1")"#,
        r#"call("refresh"); confirm("Again?"); set(local.n, 1)"#,
    ] {
        assert_eq!(codes(&view(load, fields)), ["bad-action"], "{load}");
    }
    // The same actions are fine behind a press.
    let pressed = r#"<Button onClick={call("refresh"); open("orders:1")}>Go</Button>"#;
    assert!(codes(&view("set(local.n, 1)", pressed)).is_empty());
    assert_eq!(
        codes(&view(
            "set(local.n, 1)",
            r#"<Checkbox bind={local.n} label="x" onSubmit={set(local.n, 1)} />"#
        )),
        ["unknown-prop"]
    );
    let guide = views_catalog::authoring_guide(&[]);
    assert!(guide.contains("onLoad") && guide.contains("onSubmit"));
}

#[test]
fn timers_and_the_clock_are_checked() {
    let view = |body: &str| {
        format!(r#"<View version="0.1" local={{{{ n: 0, rows: null, on: true }}}}>{body}</View>"#)
    };
    for ok in [
        r#"<Timer every={1} running={local.on} onTick={set(local.n, event)} />"#,
        r#"<If when={local.on}><Timer every={30} repeat={false} onTick={query("orders", local.rows); notify("Fresh")} /></If>"#,
        r#"<Timer every={5} onTick={confirm("Save now?"); call("save")} />"#,
        r#"<Text>{formatDate(today())} {formatTime(now(), "h:mm a")} {duration(now() - 60)}</Text>"#,
    ] {
        assert!(codes(&view(ok)).is_empty(), "{ok}: {:?}", codes(&view(ok)));
    }
    for (bad, code) in [
        (r#"<Timer onTick={set(local.n, 1)} />"#, "missing-prop"),
        (r#"<Timer every={1} onTick={call("save")} />"#, "bad-action"),
        (
            r#"<Timer every={1} onTick={open("orders:1")} />"#,
            "bad-action",
        ),
        (
            r#"<Timer every={1}><Text>Hi</Text></Timer>"#,
            "invalid-child",
        ),
        (r#"<Text>{tomorrow()}</Text>"#, "unknown-function"),
    ] {
        assert_eq!(codes(&view(bad)), [code], "{bad}");
    }
    let guide = views_catalog::authoring_guide(&[]);
    assert!(guide.contains("<Timer") && guide.contains("today()"));
}

#[test]
fn keys_hover_and_focus_are_checked() {
    let view = |root: &str, body: &str| {
        format!(
            r#"<View version="0.1" local={{{{ n: 0, q: "", over: false, r: null }}}} {root}>{body}</View>"#
        )
    };
    let body = r#"<Card onHover={set(local.over, event)}><Row onHover={set(local.n, 1)}><Text>a</Text></Row><Col onHover={notify("hi")}><Text>b</Text></Col></Card><Button onHover={set(local.over, event)} onClick={call("save")}>Save</Button><TextField bind={local.q} onFocus={set(local.n, 1)} onBlur={query("find", {q: event}, local.r)} /><TextArea bind={local.q} onBlur={set(local.q, "")} /><NumberInput bind={local.n} onFocus={call("save")} />"#;
    for root in [
        r#"onKey={set(local.n, local.n + 1)}"#,
        r#"onKey={call("save"); open("orders:1")} keys={["ctrl+s", "Escape", "?", "cmd+Enter", "ctrl++", "A", "shift+a"]}"#,
        r#"onKey={append(local.r, event)} keys={local.keys}"#,
    ] {
        let got = codes(&view(root, body));
        assert!(got.is_empty(), "{root}: {got:?}");
    }
    // A written key that names no key.
    let src = view(
        r#"onKey={set(local.n, 1)} keys={["ctrl+k", "hyper+x", "enterr", 3]}"#,
        "",
    );
    let found = check(&src).diagnostics;
    let said: Vec<_> = found
        .iter()
        .map(|d| (d.code.as_str(), d.message.as_str()))
        .collect();
    assert_eq!(
        said,
        [
            ("bad-value", "keys: \"hyper+x\" is no key"),
            ("bad-value", "keys: \"enterr\" is no key"),
            ("bad-value", "keys: 3 is no key"),
        ]
    );
    assert!(found[0].hint.as_deref().unwrap_or("").contains("escape"));
    // Shift with a character that is no letter: the character shift types is written instead.
    let src = view(
        r#"onKey={set(local.n, 1)} keys={["shift+/", "shift+?", "?"]}"#,
        "",
    );
    let found = check(&src).diagnostics;
    let said: Vec<_> = found.iter().map(|d| d.message.as_str()).collect();
    assert_eq!(
        said,
        ["keys: \"shift+/\" is no key", "keys: \"shift+?\" is no key"]
    );
    assert!(
        found[0]
            .hint
            .as_deref()
            .unwrap_or("")
            .contains("like \"?\""),
        "{:?}",
        found[0].hint
    );
    // Alt with a character only Option types: no press is named so; the key is written.
    let src = view(
        r#"onKey={set(local.n, 1)} keys={["alt+÷", "Option+„", "ctrl+alt+—", "alt+/", "alt+¿", "alt+£"]}"#,
        "",
    );
    let found = check(&src).diagnostics;
    let said: Vec<_> = found
        .iter()
        .map(|d| (d.message.as_str(), d.hint.as_deref().unwrap_or("")))
        .collect();
    let why = "with alt a key is named by the key, not by what Option types";
    assert_eq!(
        said,
        [
            (
                format!("keys: no press is named \"alt+÷\": {why}").as_str(),
                "write \"alt+/\""
            ),
            (
                format!("keys: no press is named \"Option+„\": {why}").as_str(),
                "write \"Option+W\""
            ),
            (
                format!("keys: no press is named \"ctrl+alt+—\": {why}").as_str(),
                "write \"ctrl+alt+_\""
            ),
        ]
    );
    // Keys with nothing to run.
    assert_eq!(codes(&view(r#"keys={["escape"]}"#, "")), ["missing-prop"]);
    // Too many keys.
    let many: Vec<String> = (0..33)
        .map(|i| format!("\"ctrl+{}\"", (b'a' + (i % 26) as u8) as char))
        .collect();
    let src = view(
        &format!("onKey={{set(local.n, 1)}} keys={{[{}]}}", many.join(", ")),
        "",
    );
    assert_eq!(codes(&src), ["bad-value"]);
    // The pointer passing over is no press.
    for hover in [r#"call("save")"#, r#"open("orders:1")"#] {
        let src = view(
            "",
            &format!("<Card onHover={{{hover}}}><Text>a</Text></Card>"),
        );
        assert_eq!(codes(&src), ["bad-action"], "{hover}");
    }
    let asked = view(
        "",
        r#"<Row onHover={confirm("Save?"); call("save")}><Text>a</Text></Row>"#,
    );
    assert!(codes(&asked).is_empty());
    // Only where they belong.
    for wrong in [
        r#"<Text onHover={set(local.n, 1)}>a</Text>"#,
        r#"<Checkbox bind={local.over} label="x" onFocus={set(local.n, 1)} />"#,
        r#"<Card onKey={set(local.n, 1)}><Text>a</Text></Card>"#,
        r#"<Row keys={["a"]}><Text>a</Text></Row>"#,
    ] {
        assert_eq!(codes(&view("", wrong)), ["unknown-prop"], "{wrong}");
    }
    let guide = views_catalog::authoring_guide(&[]);
    assert!(guide.contains("onKey") && guide.contains("onHover") && guide.contains("onBlur"));
}

#[test]
fn one_written_key_is_checked_as_a_list_of_one() {
    let view = |keys: &str| {
        let src = format!(
            r#"<View version="0.1" local={{{{ n: 0, k: "?" }}}} onKey={{set(local.n, 1)}} {keys}><Text>a</Text></View>"#
        );
        check(&src).diagnostics
    };
    for ok in [
        r#"keys={"?"}"#,
        r#"keys={"ctrl+k"}"#,
        r#"keys={"Escape"}"#,
        r#"keys={null}"#,
        r#"keys={local.k}"#,
    ] {
        let found = view(ok);
        assert!(found.is_empty(), "{ok}: {found:?}");
    }
    let said = |keys: &str| -> Vec<(String, String)> {
        view(keys)
            .into_iter()
            .map(|d| (d.code.to_string(), d.message))
            .collect()
    };
    let bad = |m: &str| vec![("bad-value".to_string(), m.to_string())];
    // Without braces the prop is no list, which is said once.
    assert_eq!(
        said(r#"keys="shift+/""#),
        bad("keys: expects a list in braces")
    );
    assert_eq!(
        said(r#"keys={"shift+/"}"#),
        bad("keys: \"shift+/\" is no key")
    );
    assert_eq!(said(r#"keys={3}"#), bad("keys: 3 is no key"));
    let why = "with alt a key is named by the key, not by what Option types";
    let found = view(r#"keys={"alt+÷"}"#);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(
        found[0].message,
        format!("keys: no press is named \"alt+÷\": {why}")
    );
    assert_eq!(found[0].hint.as_deref(), Some("write \"alt+/\""));
    // A written key with nothing to run it.
    let src = r#"<View version="0.1" keys={"escape"}><Text>a</Text></View>"#;
    let codes: Vec<_> = check(src).diagnostics.into_iter().map(|d| d.code).collect();
    assert_eq!(codes, ["missing-prop"]);
}
