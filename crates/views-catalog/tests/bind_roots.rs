// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! What a `bind` may name: a field of `local` or `shared`, or a loop item that stands for a
//! stored row. The validator and the runtime agree on it.

use std::rc::Rc;

use views_catalog::check;
use views_expr::Value;
use views_ir::{Doc, Limits, NodeId};
use views_runtime::{DenyAll, Frame, MemoryStore, Runtime};

fn view(body: &str) -> String {
    format!(
        r#"<View version="0.1" local={{{{ n: 1, rows: [{{done: false, tags: [{{on: false}}]}}], form: {{email: ""}} }}}} shared={{{{ items: [{{done: false}}] }}}}>{body}</View>"#
    )
}

fn codes(src: &str) -> Vec<String> {
    check(src).diagnostics.into_iter().map(|d| d.code).collect()
}

#[test]
fn every_bind_that_does_not_name_writable_state_is_refused() {
    for bad in [
        "data.x",
        "request.orders.pending",
        "local.n + 1",
        "!local.n",
        "count(local.rows)",
        "5",
        "local",
        "shared",
    ] {
        let src = view(&format!(r#"<Switch bind={{{bad}}} label="x" />"#));
        assert!(!check(&src).ok, "{bad}");
        assert_eq!(codes(&src), ["bad-bind"], "{bad}");
    }
    let src = view(r#"<Switch bind={locl.n} label="x" />"#);
    assert!(
        codes(&src).contains(&"unknown-name".to_string()),
        "{:?}",
        codes(&src)
    );
}

#[test]
fn a_bad_bind_names_the_node_and_says_how_to_fix_it() {
    let src = view(r#"<Switch bind={data.x} label="x" />"#);
    let doc = Doc::parse(&src, &Limits::default());
    let switch = doc
        .preorder()
        .into_iter()
        .find(|id| doc.nodes[id].tag == "Switch");
    let d = check(&src).diagnostics.remove(0);
    assert_eq!(d.code, "bad-bind");
    assert_eq!(d.node, switch);
    assert!(d.span.is_some());
    assert!(d.hint.unwrap_or_default().contains("read-only"));
}

#[test]
fn binds_to_state_and_to_stored_loop_items_are_accepted() {
    let src = view(
        r#"<Slider bind={local.n} />
<TextField bind={local.form.email} />
<For each={shared.items} as="it"><Checkbox bind={it.done} label="x" /></For>
<For each={local.rows} as="r"><For each={r.tags} as="t"><Checkbox bind={t.on} label="y" /></For></For>
<For each={local.rows}><Checkbox bind={item} label="z" /></For>"#,
    );
    assert!(codes(&src).is_empty(), "{:?}", codes(&src));
}

#[test]
fn a_bind_to_an_item_of_a_computed_list_is_bad_bind() {
    for each in [
        "filter(local.rows, r => !r.done)",
        "sortBy(local.rows, r => r.done)",
        "[{done: false}]",
        "local.n > 0 ? local.rows : []",
        "data.rows",
    ] {
        let src = view(&format!(
            r#"<For each={{{each}}} as="row"><Checkbox bind={{row.done}} label="x" /></For>"#
        ));
        assert_eq!(codes(&src), ["bad-bind"], "{each}");
        let hint = check(&src).diagnostics.remove(0).hint.unwrap_or_default();
        if each != "data.rows" {
            assert!(hint.contains("stored list"), "{each}: {hint}");
        }
    }
    // An item inside a loop over a computed list is no stored row either.
    let src = view(
        r#"<For each={filter(local.rows, r => r.done)} as="r"><For each={r.tags} as="t"><Checkbox bind={t.on} label="y" /></For></For>"#,
    );
    assert_eq!(codes(&src), ["bad-bind"]);
}

#[test]
fn a_bind_to_the_loop_index_is_bad_bind() {
    for body in [
        r#"<For each={local.rows} as="row" index="i"><Slider bind={i} /></For>"#,
        r#"<For each={local.rows}><Slider bind={index} /></For>"#,
    ] {
        assert_eq!(codes(&view(body)), ["bad-bind"], "{body}");
    }
}

#[test]
fn a_loop_variable_named_like_a_scope_is_reported_and_followed() {
    // The item is read and written in place of the scope; only the name is reported.
    let src = view(
        r#"<For each={shared.items} as="local"><Checkbox bind={local.done} label="x" /></For>"#,
    );
    assert_eq!(codes(&src), ["shadowed-name"]);
    let d = check(&src).diagnostics.remove(0);
    assert!(d.hint.unwrap_or_default().contains("another name"));
    for (body, want) in [
        (
            r#"<For each={local.rows} index="shared"><Text>a</Text></For>"#,
            vec!["shadowed-name"],
        ),
        (
            r#"<For each={local.rows} as="event"><Text>a</Text></For>"#,
            vec!["shadowed-name"],
        ),
        (
            r#"<For each={local.rows} as="data" index="request"><Text>a</Text></For>"#,
            vec!["shadowed-name", "shadowed-name"],
        ),
        // Over a computed list the name stands for no stored state at all.
        (
            r#"<For each={[1]} as="local"><Switch bind={local.x} label="x" /></For>"#,
            vec!["shadowed-name", "bad-bind"],
        ),
    ] {
        assert_eq!(codes(&view(body)), want, "{body}");
    }
}

fn write_ok(src: &str) -> bool {
    let rt = Runtime::new(
        Doc::parse(src, &Limits::default()),
        Rc::new(DenyAll),
        MemoryStore::handle(),
        Limits::default(),
    );
    let bound: Vec<NodeId> = rt
        .doc()
        .preorder()
        .into_iter()
        .filter(|id| rt.doc().nodes[id].bindings.contains_key("bind"))
        .collect();
    let id = bound[0];
    let loops: Vec<NodeId> = rt
        .doc()
        .ancestors(id)
        .filter(|a| a.is("For"))
        .map(|a| a.id)
        .collect();
    let mut frame = Frame::root();
    for each in loops.into_iter().rev() {
        match rt.for_frames(each, &frame).into_iter().next() {
            Some(f) => frame = f,
            None => return false,
        }
    }
    rt.write_bind(id, &frame, Value::Bool(true)).is_ok()
}

#[test]
fn the_validator_and_the_runtime_agree_on_what_a_bind_may_name() {
    let cases = [
        r#"<Switch bind={local.n} label="x" />"#,
        r#"<Switch bind={shared.flag} label="x" />"#,
        r#"<Switch bind={local} label="x" />"#,
        r#"<Switch bind={data.x} label="x" />"#,
        r#"<Switch bind={request.orders.pending} label="x" />"#,
        r#"<Switch bind={local.n > 1} label="x" />"#,
        r#"<For each={shared.items} as="it"><Switch bind={it.done} label="x" /></For>"#,
        r#"<For each={local.rows} as="r" index="i"><Switch bind={i} label="x" /></For>"#,
        r#"<For each={filter(local.rows, r => !r.done)} as="row"><Switch bind={row.done} label="x" /></For>"#,
        r#"<For each={[{done: false}]} as="row"><Switch bind={row.done} label="x" /></For>"#,
        r#"<For each={local.rows} as="r"><For each={r.tags} as="t"><Switch bind={t.on} label="y" /></For></For>"#,
        r#"<For each={[{tags: [{on: 1}]}]} as="r"><For each={r.tags} as="t"><Switch bind={t.on} label="y" /></For></For>"#,
        r#"<For each={shared.items} as="local"><Switch bind={local.done} label="x" /></For>"#,
    ];
    let mut differ = vec![];
    for body in cases {
        let src = view(body);
        let valid = !check(&src).diagnostics.iter().any(|d| d.code == "bad-bind");
        if valid != write_ok(&src) {
            differ.push(body);
        }
    }
    assert!(
        differ.is_empty(),
        "validator and runtime disagree on {differ:#?}"
    );
}
