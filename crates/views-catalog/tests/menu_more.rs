// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The validator on submenus (a `Menu` inside a `Menu`, at most three deep), key hints on
//! menu items, `MenuRadio` and `ContextMenu`.

use views_catalog::{MAX_MENU_DEPTH, authoring_guide, check, component};

/// The diagnostic codes for `body` inside a view with a little local state.
fn codes(body: &str) -> Vec<String> {
    let src = format!(
        r#"<View version="0.1" local={{{{ n: 0, sort: "a", rows: [1, 2] }}}}>{body}</View>"#
    );
    check(&src)
        .diagnostics
        .into_iter()
        .map(|d| d.code)
        .collect()
}

#[track_caller]
fn clean(body: &str) {
    let got = codes(body);
    assert!(got.is_empty(), "{body}: {got:?}");
}

#[track_caller]
fn only(body: &str, code: &str) {
    assert_eq!(codes(body), [code], "{body}");
}

fn nest(depth: usize) -> String {
    let mut body = r#"<MenuItem label="x" />"#.to_string();
    for i in 0..depth {
        body = format!(r#"<Menu label="L{i}">{body}</Menu>"#);
    }
    body
}

/// Given menus inside menus, when validated, then up to three deep is valid and a fourth is
/// an `invalid-child`, through branches and loops too.
#[test]
fn a_submenu_stands_at_most_three_deep() {
    assert_eq!(MAX_MENU_DEPTH, 3);
    clean(&nest(2));
    clean(&nest(3));
    only(&nest(4), "invalid-child");
    clean(
        r#"<Menu label="A"><If when={local.n > 0}><Menu label="B"><MenuItem label="x" /></Menu></If></Menu>"#,
    );
    only(
        r#"<ContextMenu><Text>Row</Text>{BODY}</ContextMenu>"#
            .replace("{BODY}", &nest(3))
            .as_str(),
        "invalid-child",
    );
}

/// Given a `shortcut` on an item, when validated, then a key written as `onKey` keys are is
/// valid, and one that names no key is a `bad-value`.
#[test]
fn an_item_takes_a_key_hint() {
    let item =
        |k: &str| format!(r#"<Menu label="A"><MenuItem label="Copy" shortcut="{k}" /></Menu>"#);
    for k in ["ctrl+c", "meta+shift+z", "cmd+c", "f2", "alt+enter"] {
        clean(&item(k));
    }
    only(&item("ctrl+"), "bad-value");
    only(&item("hyper+q"), "bad-value");
    assert!(
        component("MenuItem")
            .and_then(|c| c.prop("shortcut"))
            .is_some()
    );
}

/// Given a `MenuRadio`, when validated, then it is valid in a menu (and in a branch there),
/// needs `bind` and `options`, takes only a path to bind, and stands nowhere else.
#[test]
fn a_radio_set_stands_in_a_menu() {
    clean(r#"<Menu label="Sort"><MenuRadio bind={local.sort} options={["a", "b"]} /></Menu>"#);
    clean(
        r#"<Menu label="Sort"><If when={local.n == 0}><MenuRadio bind={local.sort} options={["a"]} onChange={set(local.n, 1)} /></If></Menu>"#,
    );
    only(
        r#"<Menu label="Sort"><MenuRadio bind={local.sort + "x"} options={["a", "b"]} /></Menu>"#,
        "bad-bind",
    );
    only(
        r#"<Menu label="Sort"><MenuRadio bind={local.sort} /></Menu>"#,
        "missing-prop",
    );
    only(
        r#"<Row><MenuRadio bind={local.sort} options={["a"]} /></Row>"#,
        "misplaced",
    );
}

/// Given a `ContextMenu`, when validated, then its content may be anything and its items
/// stand in it as they do in a menu; the guide describes it.
#[test]
fn a_context_menu_holds_content_and_items() {
    clean(
        r#"<ContextMenu><Card><Text>Report.pdf</Text></Card><MenuItem label="Rename" /><Divider /><MenuRadio bind={local.sort} options={["a"]} /><Menu label="Move"><MenuItem label="Up" /></Menu><If when={local.n > 0}><MenuItem label="Undo" /></If></ContextMenu>"#,
    );
    assert!(component("ContextMenu").is_some());
    let guide = authoring_guide(&[]);
    assert!(guide.contains("ContextMenu") && guide.contains("MenuRadio"));
}
