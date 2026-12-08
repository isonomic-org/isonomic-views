// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The demo app end to end, as a reader uses it: the pointer, the keyboard and focus, the
//! wheel, window sizes, quick repeated input and a lot of data. Each case starts a new app.
//! `qa/e2e/run.sh` runs this file with a recording of every step.
//!
//! Like `smoke.rs`, this file has its own `main`: the UI platform must be created on the
//! main thread.

mod e2e_support;

use std::time::Duration;

use e2e_support::{Case, Demo, centre, inside, orders, run};
use ui::{point, px, test::TestWindowExt};
use views_gpui::{Edit, Host, Severity, Value};
use views_host_demo::{OrdersHost, VIEW};

/// Every order is approved with the pointer, top row first: the list empties, the empty
/// message shows, and the host saw each order once, in order.
fn pointer_approves_every_order() {
    let mut d = Demo::open("pointer_approves_every_order");
    for left in (0..3).rev() {
        d.press_label("Approve", 0);
        assert_eq!(d.open_orders(), left);
    }
    assert_eq!(d.approved(), ["A-1001", "A-1002", "A-1003"]);
    assert!(d.labelled("Approve").is_empty());
    assert_eq!(
        d.state("shared.approved").as_list().map(<[Value]>::len),
        Some(3)
    );
    assert_eq!(d.log().len(), 3);
}

/// Approving the last row first leaves the others in place.
fn pointer_approves_the_last_row_first() {
    let mut d = Demo::open("pointer_approves_the_last_row_first");
    d.press_label("Approve", 2);
    assert_eq!(d.approved(), ["A-1003"]);
    d.press_label("Approve", 0);
    assert_eq!(d.approved(), ["A-1003", "A-1001"]);
    assert_eq!(d.open_orders(), 1);
}

/// The toolbar adds orders and switches the theme; the view keeps its state through both.
fn toolbar_adds_orders_and_switches_the_theme() {
    let mut d = Demo::open("toolbar_adds_orders_and_switches_the_theme");
    d.press_label("Approve", 0);
    for n in 0..3 {
        d.press("new-order");
        assert_eq!(d.open_orders(), 3 + n);
    }
    d.press("theme");
    assert!(d.dark());
    assert_eq!(d.state("local.last"), Value::str("A-1001"));
    d.press("theme");
    assert!(!d.dark());
    assert_eq!(d.open_orders(), 5);
}

/// The pointer over a button and off it again changes nothing in the app.
fn hovering_changes_nothing() {
    let mut d = Demo::open("hovering_changes_nothing");
    let buttons = d.labelled("Approve");
    for b in &buttons {
        d.hover_at(centre(b));
    }
    d.hover_at(point(px(5.), px(600.)));
    assert_eq!(d.open_orders(), 3);
    assert!(d.approved().is_empty());
}

/// A press on empty space or on text does nothing.
fn clicks_off_the_buttons_do_nothing() {
    let mut d = Demo::open("clicks_off_the_buttons_do_nothing");
    for (x, y) in [(40., 120.), (360., 300.), (700., 620.), (100., 238.)] {
        d.click_at(point(px(x), px(y)));
    }
    assert_eq!(d.open_orders(), 3);
    assert!(d.approved().is_empty());
    assert!(d.log().is_empty());
}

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

/// A drag across an order's line selects its text, and copy puts it on the clipboard.
fn dragging_across_a_line_selects_and_copies_it() {
    let mut d = Demo::open("dragging_across_a_line_selects_and_copies_it");
    let b = d.labelled("Approve")[0].bounds();
    let y = f32::from(b.origin.y + b.size.height / 2.);
    d.drag(point(px(30.), px(y)), point(px(200.), px(y)));
    let copy = if cfg!(target_os = "macos") {
        "cmd-c"
    } else {
        "ctrl-c"
    };
    d.key(copy);
    let text = d.clipboard().unwrap_or_default();
    assert!(text.contains("A-1001"), "copied {text:?}");
    assert!(d.approved().is_empty(), "the drag pressed nothing");
}

/// A right click or a double click on text presses nothing.
fn right_and_double_clicks_on_text_press_nothing() {
    let mut d = Demo::open("right_and_double_clicks_on_text_press_nothing");
    let b = d.labelled("Approve")[0].bounds();
    let at = point(px(80.), b.origin.y + b.size.height / 2.);
    d.cx.update_window(d.h, move |_, window, cx| {
        use ui::test::TestEventExt;
        window.pointer_down(at, ui::MouseButton::Right, cx);
        window.pointer_up(at, ui::MouseButton::Right, cx);
    })
    .expect("window");
    d.frames();
    d.step("right click on the first line");
    d.click_at(at);
    d.click_at(at);
    assert!(d.approved().is_empty());
    assert_eq!(d.open_orders(), 3);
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

/// Ten thousand orders open within a few seconds and the app stays responsive: a press on
/// the toolbar is handled within a second (five in a debug build).
fn ten_thousand_orders_stay_responsive() {
    let mut d = Demo::with(
        "ten_thousand_orders_stay_responsive",
        OrdersHost::with_orders(orders(10_000)),
        720.,
        640.,
    );
    let took = d.timed(|d| d.press("new-order"));
    // An unoptimised build is several times slower; it gets more room.
    let limit = Duration::from_secs(if cfg!(debug_assertions) { 5 } else { 1 });
    assert!(took < limit, "a press took {took:?}");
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

/// The source streams in a few bytes at a time, as a model writes it: every prefix draws,
/// and the finished view works.
fn the_view_streams_in_and_works() {
    let mut d = Demo::open("the_view_streams_in_and_works");
    let pane = d.pane();
    d.cx.update(|cx| {
        pane.update(cx, |p, cx| {
            p.set_source("", cx);
        })
    });
    d.frames();
    let bytes = VIEW.as_bytes();
    let mut at = 0;
    while at < bytes.len() {
        let mut end = (at + 37).min(bytes.len());
        while !VIEW.is_char_boundary(end) {
            end += 1;
        }
        let chunk = &VIEW[at..end];
        d.cx.update(|cx| {
            pane.update(cx, |p, cx| {
                p.append(chunk, cx);
            })
        });
        d.frames();
        at = end;
    }
    d.step("streamed in");
    assert_eq!(d.open_orders(), 3);
    d.press_label("Approve", 0);
    assert_eq!(d.approved(), ["A-1001"]);
}

/// Edits to the source while the reader works keep the state; an edit that breaks the
/// markup draws something and an edit back restores the view.
fn edits_keep_state_and_survive_broken_markup() {
    let mut d = Demo::open("edits_keep_state_and_survive_broken_markup");
    d.press_label("Approve", 0);
    let pane = d.pane();
    let edit = |d: &mut Demo, find: &str, replace: &str| {
        let e = Edit::new(find, replace);
        let r =
            d.cx.update(|cx| pane.update(cx, |p, cx| p.apply_edits(&[e], cx)));
        assert!(r.is_ok(), "{find:?}: {r:?}");
        d.frames();
        d.step(&format!("edit {find:?}"));
    };
    edit(&mut d, "Open orders", "Waiting orders");
    edit(&mut d, "</Row>\n    </For>", "\n    </For>");
    edit(&mut d, "\n    </For>", "</Row>\n    </For>");
    assert_eq!(d.state("local.last"), Value::str("A-1001"));
    d.press_label("Approve", 0);
    assert_eq!(d.approved(), ["A-1001", "A-1002"]);
}

/// The status line counts the view's problems: a view with a bad expression says so.
fn the_status_line_counts_problems() {
    let mut d = Demo::open("the_status_line_counts_problems");
    let pane = d.pane();
    let r = d.cx.update(|cx| {
        pane.update(cx, |p, cx| {
            p.apply_edits(
                &[Edit::new("len(data.orders) == 0", "len(data.orders) ==")],
                cx,
            )
        })
    });
    assert!(r.is_ok());
    d.frames();
    d.step("broken expression");
    assert!(
        !d.diagnostics().is_empty(),
        "a broken expression is reported"
    );
}

const CASES: &[Case] = &[
    Case {
        name: "pointer_approves_every_order",
        run: pointer_approves_every_order,
        known: None,
    },
    Case {
        name: "pointer_approves_the_last_row_first",
        run: pointer_approves_the_last_row_first,
        known: None,
    },
    Case {
        name: "toolbar_adds_orders_and_switches_the_theme",
        run: toolbar_adds_orders_and_switches_the_theme,
        known: None,
    },
    Case {
        name: "hovering_changes_nothing",
        run: hovering_changes_nothing,
        known: None,
    },
    Case {
        name: "clicks_off_the_buttons_do_nothing",
        run: clicks_off_the_buttons_do_nothing,
        known: None,
    },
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
        name: "dragging_across_a_line_selects_and_copies_it",
        run: dragging_across_a_line_selects_and_copies_it,
        known: None,
    },
    Case {
        name: "right_and_double_clicks_on_text_press_nothing",
        run: right_and_double_clicks_on_text_press_nothing,
        known: None,
    },
    Case {
        name: "stray_keys_do_nothing",
        run: stray_keys_do_nothing,
        known: None,
    },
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
    Case {
        name: "the_view_streams_in_and_works",
        run: the_view_streams_in_and_works,
        known: None,
    },
    Case {
        name: "edits_keep_state_and_survive_broken_markup",
        run: edits_keep_state_and_survive_broken_markup,
        known: None,
    },
    Case {
        name: "the_status_line_counts_problems",
        run: the_status_line_counts_problems,
        known: None,
    },
];

fn main() {
    run(CASES);
}
