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
