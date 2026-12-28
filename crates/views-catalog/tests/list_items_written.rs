// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The `Item`s of a `List` may be written out or made by `If`, `Else` and `For` inside the
//! list; anything written beside them is not drawn and says so.

use views_catalog::check;

/// The codes of the diagnostics of a view with this body.
fn codes(body: &str) -> Vec<String> {
    let src = format!("<View version=\"0.1\" local={{{{ more: true }}}}>{body}</View>");
    let found = check(&src).diagnostics;
    found
        .into_iter()
        .map(|d| format!("{} {} {:?}", d.code, d.message, d.span))
        .collect()
}

#[test]
fn items_made_by_loops_and_branches_are_in_place() {
    for body in [
        "<List><For each={[1, 2]}><Item>{item}</Item></For></List>",
        "<List><If when={local.more}><Item>a</Item></If><Else><Item>b</Item></Else></List>",
        "<List ordered><Item>a</Item><For each={[1]}><If when={item > 0}><Item>{item}</Item></If></For></List>",
    ] {
        assert!(codes(body).is_empty(), "{body}: {:?}", codes(body));
    }
}

#[test]
fn what_stands_beside_items_is_flagged() {
    for body in [
        "<List><Item>a</Item><Text>b</Text></List>",
        "<List><For each={[1]}><Item>{item}</Item><Badge>x</Badge></For></List>",
    ] {
        let found = codes(body);
        assert_eq!(found.len(), 1, "{body}: {found:?}");
        assert!(found[0].starts_with("invalid-child"), "{found:?}");
    }
}

#[test]
fn an_item_outside_a_list_is_misplaced_even_in_a_loop() {
    let found = codes("<For each={[1]}><Item>{item}</Item></For>");
    assert!(
        found.iter().any(|c| c.starts_with("misplaced")),
        "{found:?}"
    );
}
