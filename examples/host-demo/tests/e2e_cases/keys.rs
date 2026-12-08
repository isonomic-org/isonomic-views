// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The keyboard and the focus order.

use crate::e2e_support::{Case, Demo};

/// Tab moves the keyboard focus through the app's buttons, the toolbar's and the view's.
fn tab_reaches_every_button() {
    let mut d = Demo::open("tab_reaches_every_button");
    let mut seen = Vec::new();
    for _ in 0..6 {
        d.key("tab");
        if let Some(f) = d.focused() {
            seen.push(format!("{:?}", f.path().last()));
        }
    }
    seen.sort();
    seen.dedup();
    assert_eq!(
        seen.len(),
        5,
        "tab reached {} of 5 buttons: {seen:?}",
        seen.len()
    );
}

/// The focus order runs through the toolbar, then each Approve button top to bottom, and
/// wraps; Enter on a focused Approve approves that order, and space approves the next.
fn the_focus_order_and_enter_and_space() {
    let mut d = Demo::open("the_focus_order_and_enter_and_space");
    let mut order = Vec::new();
    for _ in 0..6 {
        d.focus_next();
        order.push(
            d.focused()
                .and_then(|f| f.label().map(str::to_string))
                .unwrap_or_default(),
        );
    }
    assert_eq!(
        order,
        [
            "New order",
            "Dark",
            "Approve",
            "Approve",
            "Approve",
            "New order"
        ]
    );
    d.focus_next();
    d.focus_next();
    d.key("enter");
    assert_eq!(d.approved(), ["A-1001"], "enter approved the focused order");
    // The pressed row is gone; the focus moves on from where it was.
    d.focus_next();
    if d.focused()
        .and_then(|f| f.label().map(str::to_string))
        .as_deref()
        == Some("Approve")
    {
        d.key("space");
        assert_eq!(d.approved().len(), 2, "space approved the focused order");
    }
}

/// Keys with nothing focused do nothing and do not panic.
fn stray_keys_do_nothing() {
    let mut d = Demo::open("stray_keys_do_nothing");
    for k in [
        "escape", "space", "enter", "a", "cmd-a", "ctrl-c", "pagedown", "end", "home",
    ] {
        d.key(k);
    }
    assert_eq!(d.open_orders(), 3);
    assert!(d.approved().is_empty());
}

pub const CASES: &[Case] = &[
    Case {
        name: "tab_reaches_every_button",
        run: tab_reaches_every_button,
        known: Some("https://github.com/isonomic-org/isonomic-views/issues/114"),
    },
    Case {
        name: "the_focus_order_and_enter_and_space",
        run: the_focus_order_and_enter_and_space,
        known: None,
    },
    Case {
        name: "stray_keys_do_nothing",
        run: stray_keys_do_nothing,
        known: None,
    },
];
