// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The wheel and window sizes.

use crate::e2e_support::{Case, Demo, inside, orders};
use ui::{point, px};
use views_gpui::Value;
use views_host_demo::OrdersHost;

/// With more orders than fit, the wheel over the list brings the last one into sight.
fn wheel_scrolls_a_long_list() {
    let mut d = Demo::with(
        "wheel_scrolls_a_long_list",
        OrdersHost::with_orders(orders(40)),
        720.,
        640.,
    );
    let (w, h) = d.viewport();
    for _ in 0..10 {
        d.wheel_at(point(px(360.), px(400.)), -400.);
    }
    let last = d.labelled("Approve").pop().expect("approve buttons");
    assert!(
        inside(&last, w, h) && last.visible(),
        "the last row can be reached: {:?}",
        last.bounds()
    );
}

/// The window narrows to a phone's width and grows to a wide screen: every button stays
/// inside the window and the view keeps its state.
fn resizing_keeps_everything_in_the_window() {
    let mut d = Demo::open("resizing_keeps_everything_in_the_window");
    d.press_label("Approve", 0);
    for (w, h) in [(360., 640.), (480., 400.), (1600., 1000.), (720., 640.)] {
        d.resize(w, h);
        assert_eq!(d.viewport(), (w, h));
        for b in d.labelled("Approve") {
            assert!(
                inside(&b, w, h),
                "{w}x{h}: Approve at {:?} is outside",
                b.bounds()
            );
        }
        assert_eq!(d.state("local.last"), Value::str("A-1001"), "{w}x{h}");
    }
    assert_eq!(d.open_orders(), 2);
}

/// A very small window does not panic and keeps the state.
fn a_tiny_window_does_not_break() {
    let mut d = Demo::open("a_tiny_window_does_not_break");
    for (w, h) in [(120., 90.), (1., 1.), (300., 200.)] {
        d.resize(w, h);
    }
    assert_eq!(d.open_orders(), 3);
}

pub const CASES: &[Case] = &[
    Case {
        name: "wheel_scrolls_a_long_list",
        run: wheel_scrolls_a_long_list,
        known: Some("https://github.com/isonomic-org/isonomic-views/issues/115"),
    },
    Case {
        name: "resizing_keeps_everything_in_the_window",
        run: resizing_keeps_everything_in_the_window,
        known: None,
    },
    Case {
        name: "a_tiny_window_does_not_break",
        run: a_tiny_window_does_not_break,
        known: None,
    },
];
