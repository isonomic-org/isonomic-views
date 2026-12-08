// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Quick repeated input, and a host that refuses a call.

use crate::e2e_support::{Case, Demo, orders};
use ui::test::TestWindowExt;
use views_gpui::{Host, Value};
use views_host_demo::OrdersHost;

/// Two quick presses on the same Approve button, with no frame between them, approve the
/// order once: the second press must not add it to the approved list again.
fn a_double_press_approves_once() {
    let mut d = Demo::open("a_double_press_approves_once");
    let b = d.labelled("Approve")[0]
        .path()
        .last()
        .cloned()
        .expect("button");
    d.cx.update_window(d.h, |_, window, cx| {
        window.click(b.clone(), cx);
        window.click(b, cx);
    })
    .expect("window");
    d.frames();
    d.step("double press on the first Approve");
    assert_eq!(d.approved(), ["A-1001"]);
    let shared = d.state("shared.approved");
    assert_eq!(
        shared,
        Value::list(vec![Value::str("A-1001")]),
        "approved once in the view"
    );
    let err = d.state("request.approve.error");
    assert_eq!(
        err,
        Value::Null,
        "the second press reached the host again: {err:?}"
    );
}

/// A press on an order the app already removed shows the error the host gave, and the order
/// is not counted as approved.
fn approving_a_removed_order_shows_the_hosts_error() {
    let mut d = Demo::open("approving_a_removed_order_shows_the_hosts_error");
    // The first order goes elsewhere in the app; the view has not been told yet.
    let host = d.host();
    host.call(
        "approve",
        &Value::map([("id".to_string(), Value::str("A-1001"))].into()),
    )
    .expect("approve");
    d.press_label("Approve", 0);
    let err = d.state("request.approve.error");
    assert!(err.to_text().contains("no open order"), "error: {err:?}");
    assert_eq!(
        d.state("shared.approved"),
        Value::list(vec![]),
        "a refused call approves nothing"
    );
}

/// Fifty orders arrive in a burst and the theme flips twenty times; the app keeps up and
/// every order shows.
fn a_burst_of_input_keeps_up() {
    let mut d = Demo::open("a_burst_of_input_keeps_up");
    for _ in 0..50 {
        d.cx.update_window(d.h, |_, window, cx| window.click("new-order", cx))
            .expect("window");
    }
    d.frames();
    d.step("50 new orders");
    assert_eq!(d.open_orders(), 53);
    for _ in 0..20 {
        d.cx.update_window(d.h, |_, window, cx| window.click("theme", cx))
            .expect("window");
    }
    d.frames();
    d.step("theme 20 times");
    assert!(!d.dark());
    let ids: Vec<String> = d
        .state("data.orders")
        .as_list()
        .unwrap_or(&[])
        .iter()
        .map(|o| o.field("id").to_text())
        .collect();
    let mut unique = ids.clone();
    unique.sort();
    unique.dedup();
    assert_eq!(unique.len(), ids.len(), "every new order has its own id");
}

/// Approving thirty orders one after another in quick presses: each reaches the host once.
fn rapid_approvals_each_reach_the_host_once() {
    let mut d = Demo::with(
        "rapid_approvals_each_reach_the_host_once",
        OrdersHost::with_orders(orders(30)),
        720.,
        640.,
    );
    for _ in 0..30 {
        d.press_label("Approve", 0);
    }
    let approved = d.approved();
    assert_eq!(approved.len(), 30, "{approved:?}");
    assert_eq!(d.open_orders(), 0);
}

pub const CASES: &[Case] = &[
    Case {
        name: "a_double_press_approves_once",
        run: a_double_press_approves_once,
        known: Some("https://github.com/isonomic-org/isonomic-views/issues/119"),
    },
    Case {
        name: "approving_a_removed_order_shows_the_hosts_error",
        run: approving_a_removed_order_shows_the_hosts_error,
        known: None,
    },
    Case {
        name: "a_burst_of_input_keeps_up",
        run: a_burst_of_input_keeps_up,
        known: None,
    },
    Case {
        name: "rapid_approvals_each_reach_the_host_once",
        run: rapid_approvals_each_reach_the_host_once,
        known: None,
    },
];
