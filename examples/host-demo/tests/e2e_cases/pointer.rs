// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The pointer: presses, hover, clicks off the buttons, a right and a double click, and a
//! drag that selects text.

use crate::e2e_support::{Case, Demo, centre};
use ui::{point, px};
use views_gpui::Value;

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

pub const CASES: &[Case] = &[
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
        name: "dragging_across_a_line_selects_and_copies_it",
        run: dragging_across_a_line_selects_and_copies_it,
        known: None,
    },
    Case {
        name: "right_and_double_clicks_on_text_press_nothing",
        run: right_and_double_clicks_on_text_press_nothing,
        known: None,
    },
];
