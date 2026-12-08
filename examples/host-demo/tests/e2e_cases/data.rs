// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! A lot of data: 500 and 10 000 orders.

use crate::e2e_support::{Case, Demo, orders};
use views_gpui::Severity;
use views_host_demo::OrdersHost;

/// Totals over 500 orders are right and the view draws without hiding a part.
fn five_hundred_orders_draw_in_full() {
    let mut d = Demo::with(
        "five_hundred_orders_draw_in_full",
        OrdersHost::with_orders(orders(500)),
        720.,
        640.,
    );
    assert_eq!(d.open_orders(), 500);
    assert!(!d.truncated(), "the view hid a part of itself");
    let errors: Vec<_> = d
        .diagnostics()
        .into_iter()
        .filter(|x| x.severity == Severity::Error)
        .collect();
    assert!(errors.is_empty(), "{errors:?}");
}

/// Ten thousand orders open and the app still takes a press on the toolbar. The time it
/// takes is in the run's table (`results.tsv`) but not asserted: a busy machine is slower.
fn ten_thousand_orders_stay_responsive() {
    let mut d = Demo::with(
        "ten_thousand_orders_stay_responsive",
        OrdersHost::with_orders(orders(10_000)),
        720.,
        640.,
    );
    assert_eq!(d.open_orders(), 10_000);
    d.press("new-order");
    let total = d.host().open().len();
    assert_eq!(total, 10_001);
}

/// With 10 000 orders the Open value card shows their total, not a dash.
fn ten_thousand_orders_show_their_total() {
    let mut d = Demo::with(
        "ten_thousand_orders_show_their_total",
        OrdersHost::with_orders(orders(10_000)),
        720.,
        640.,
    );
    let pane = d.pane();
    let rows = d.labelled("Approve").len();
    let value = d.cx.update(|cx| {
        let p = pane.read(cx);
        let doc = p.runtime().doc();
        let stats: Vec<_> = doc
            .preorder()
            .into_iter()
            .filter(|id| doc.nodes[id].tag == "Stat")
            .collect();
        stats.get(1).and_then(|id| p.shown(*id)).map(str::to_string)
    });
    assert!(rows > 0, "no rows drawn");
    assert!(
        value.as_deref().is_some_and(|v| v.contains('$')),
        "the open value of 10000 orders shows {value:?}"
    );
}

pub const CASES: &[Case] = &[
    Case {
        name: "five_hundred_orders_draw_in_full",
        run: five_hundred_orders_draw_in_full,
        known: Some("https://github.com/isonomic-org/isonomic-views/issues/116"),
    },
    Case {
        name: "ten_thousand_orders_stay_responsive",
        run: ten_thousand_orders_stay_responsive,
        known: None,
    },
    Case {
        name: "ten_thousand_orders_show_their_total",
        run: ten_thousand_orders_show_their_total,
        known: Some("https://github.com/isonomic-org/isonomic-views/issues/118"),
    },
];
