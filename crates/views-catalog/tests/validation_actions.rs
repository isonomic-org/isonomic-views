// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Action lists: the shape of the list, how many arguments each action takes and where
//! it may write.

use views_catalog::check;
use views_ir::Severity;

fn diags(actions: &str) -> Vec<(String, String)> {
    check(&format!(
        r#"<View version="0.1"><Button onClick={{{actions}}}>Go</Button></View>"#
    ))
    .diagnostics
    .into_iter()
    .map(|d| (d.code, d.message))
    .collect()
}

#[test]
fn an_action_list_is_calls_separated_by_semicolons() {
    // An empty action list is an empty expression: warned of and left out.
    assert_eq!(
        diags("").into_iter().map(|d| d.0).collect::<Vec<_>>(),
        ["empty-expression"]
    );
    for ok in [
        "set(local.x, 1);",
        "set(local.x, 1); toggle(local.y); reset()",
        " set( local.x , {a: [1, 2]} ) ",
        "notify(\"a; b\")",
    ] {
        assert!(diags(ok).is_empty(), "{ok}: {:?}", diags(ok));
    }
    for (bad, code) in [
        ("1", "bad-action"),
        ("set", "bad-action"),
        ("local.x", "bad-action"),
        ("x => set(local.x, 1)", "bad-action"),
        ("local.x = 1", "expr-syntax"),
        ("set(local.x, 1) toggle(local.y)", "expr-syntax"),
        ("set(local.x 1)", "expr-syntax"),
        ("set(local.x, 1), toggle(local.y)", "expr-syntax"),
    ] {
        let d = diags(bad);
        assert_eq!(d.len(), 1, "{bad}: {d:?}");
        assert_eq!(d[0].0, code, "{bad}: {d:?}");
    }
    // Every wrong action in a list is reported, not only the first.
    let d = diags("Set(local.x, 1); 2; upper(\"a\"); toggle(local.y)");
    assert_eq!(d.len(), 3, "{d:?}");
    assert!(d.iter().all(|d| d.0 == "bad-action"));
    assert!(d[0].1.contains("'Set' is not an action"));
    assert!(d[2].1.contains("'upper' is not an action"));
}

#[test]
fn each_action_takes_its_number_of_arguments() {
    for ok in [
        "reset()",
        "reset(local.x)",
        "query(\"q\", local.r)",
        "query(\"q\", {a: 1}, shared.r)",
        "call(\"f\")",
        "call(\"f\", {a: 1})",
        "call(\"f\", {a: 1}, local.r)",
        "notify(\"a\")",
        "notify(\"a\", \"danger\")",
        "notify(\"a\", local.tone)",
        "confirm(\"sure?\"); reset()",
        "confirm({title: \"t\", text: \"x\", ok: \"y\", cancel: \"n\", tone: \"warning\"}); reset()",
        "open(\"doc:a\")",
    ] {
        assert!(diags(ok).is_empty(), "{ok}: {:?}", diags(ok));
    }
    for (bad, says) in [
        ("set(local.x)", "set() takes 2 arguments"),
        ("set(local.x, 1, 2)", "set() takes 2 arguments"),
        ("append(local.x)", "append() takes 2 arguments"),
        ("remove(local.x)", "remove() takes 2 arguments"),
        ("toggle(local.x, 1)", "toggle() takes 1 argument"),
        ("reset(local.x, 2)", "reset() takes 0 to 1 arguments"),
        ("query(\"q\")", "query() takes 2 to 3 arguments"),
        (
            "query(\"q\", 1, local.r, 4)",
            "query() takes 2 to 3 arguments",
        ),
        ("call()", "call() takes 1 to 3 arguments"),
        (
            "call(\"f\", 1, local.r, 4)",
            "call() takes 1 to 3 arguments",
        ),
        ("open()", "open() takes 1 argument"),
        ("notify()", "notify() takes 1 to 2 arguments"),
        (
            "notify(\"a\", \"info\", 3)",
            "notify() takes 1 to 2 arguments",
        ),
        (
            "confirm(\"a\", \"b\"); reset()",
            "confirm() takes 1 argument",
        ),
    ] {
        let d = diags(bad);
        assert_eq!(d.len(), 1, "{bad}: {d:?}");
        assert_eq!(d[0].0, "bad-action", "{bad}");
        assert!(d[0].1.ends_with(says), "{bad}: {d:?}");
    }
    // No arguments at all is one finding, not a second one about the missing path.
    assert_eq!(diags("toggle()").len(), 1);
    assert_eq!(diags("set()").len(), 1);
}

#[test]
fn actions_write_only_to_local_and_shared() {
    for bad in [
        "set(data.x, 1)",
        "set(request.x, 1)",
        "set(event, 1)",
        "set(\"local.x\", 1)",
        "set(local.xs[local.i], 1)",
        "toggle(!local.x)",
        "append(data.xs, 1)",
        "remove(data.xs, 0)",
        "reset(data.x)",
        "query(\"q\", data.r)",
        "query(\"q\", {}, data.r)",
        "query(\"q\", local.args, request.r)",
        "call(\"f\", {}, data.r)",
    ] {
        let d = diags(bad);
        assert_eq!(d.len(), 1, "{bad}: {d:?}");
        assert!(
            d[0].0 == "bad-action" && d[0].1.ends_with("needs a local.* or shared.* path"),
            "{bad}: {d:?}"
        );
    }
    // With two arguments the second one of call() is its arguments, not where to store.
    assert!(diags("call(\"f\", data.x)").is_empty());
    // A loop variable is a path into the list it comes from.
    let r = check(
        r#"<View version="0.1"><For each={shared.xs} as="x">
  <Button onClick={set(x.done, true); toggle(x.open); query("q", x.id, x.result)}>Go</Button>
</For></View>"#,
    );
    assert!(r.diagnostics.is_empty(), "{:?}", r.diagnostics);
}

#[test]
fn only_a_confirm_earlier_in_the_same_list_allows_open_on_a_timer() {
    let timer = |a: &str| {
        check(&format!(
            r#"<View version="0.1"><Timer every="1" onTick={{{a}}} /></View>"#
        ))
        .diagnostics
        .into_iter()
        .map(|d| d.code)
        .collect::<Vec<_>>()
    };
    assert_eq!(
        timer("confirm(\"go?\"); open(\"doc:x\"); call(\"f\")"),
        [""; 0]
    );
    assert_eq!(
        timer("set(local.n, local.n + 1); notify(\"tick\")"),
        [""; 0]
    );
    assert_eq!(
        timer("open(\"doc:x\"); confirm(\"go?\"); reset()"),
        ["bad-action"]
    );
    assert_eq!(
        timer("open(\"doc:x\"); call(\"f\")"),
        ["bad-action", "bad-action"]
    );
    // The same prop name on something that is not a timer is just unknown.
    let d = check(r#"<View version="0.1"><Button onTick={open("doc:x")}>a</Button></View>"#)
        .diagnostics;
    assert_eq!(d.len(), 1);
    assert_eq!(d[0].code, "unknown-prop");
    assert_eq!(d[0].hint.as_deref(), Some("did you mean 'onClick'?"));
}

#[test]
fn a_literal_open_target_of_no_written_kind_is_a_warning() {
    let codes = |t: &str| {
        check(&format!(
            r#"<View version="0.1"><Button onClick={{open("{t}")}}>Go</Button></View>"#
        ))
        .diagnostics
        .into_iter()
        .map(|d| (d.code, d.severity))
        .collect::<Vec<_>>()
    };
    for t in [
        "doc:plan",
        "orders:42",
        "https://example.test",
        "mailto:a@b.test",
    ] {
        assert_eq!(codes(t), [], "{t}");
    }
    for t in ["javascript:x", "file:///etc/passwd", "plan"] {
        assert_eq!(
            codes(t),
            [("bad-value".to_string(), Severity::Warning)],
            "{t}"
        );
    }
}

#[test]
fn increment_and_insert_at_write_to_state_paths() {
    for ok in [
        "increment(local.n)",
        "increment(local.n, -2)",
        "insertAt(local.items, 0, \"a\")",
    ] {
        assert!(diags(ok).is_empty(), "{ok}: {:?}", diags(ok));
    }
    for bad in [
        "increment()",
        "increment(local.n, 1, 2)",
        "insertAt(local.items, 0)",
        "increment(data.n)",
        "insertAt(1, 0, 2)",
    ] {
        assert!(
            diags(bad).iter().any(|d| d.0 == "bad-action"),
            "{bad}: {:?}",
            diags(bad)
        );
    }
}

#[test]
fn the_actions_in_both_branches_of_an_if_are_checked() {
    for ok in [
        "if(local.n > 1, set(local.n, 0))",
        "if(local.n > 1, [set(local.n, 0), notify(\"Reset\")], increment(local.n))",
        "if(local.a, if(local.b, toggle(local.c)), [])",
    ] {
        assert!(diags(ok).is_empty(), "{ok}: {:?}", diags(ok));
    }
    for bad in [
        "if(local.n > 1)",
        "if(true, nosuch(local.x))",
        "if(true, set(local.x, 1), [toggle(1)])",
        "if(true, set(local.x, 1), set(local.y, 2), set(local.z, 3))",
    ] {
        assert!(
            diags(bad).iter().any(|d| d.0 == "bad-action"),
            "{bad}: {:?}",
            diags(bad)
        );
    }
}
