// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! A `ScrollArea` and the keys and the wheel: Page Down, Page Up, Home and End move the
//! area the focus is in, a field keeps its own Home and End, and the wheel over an area
//! inside another moves only the inner one until it reaches its end, then the outer one.
//!
//! The UI platform must be created on the main thread, so this file has its own `main`.

mod layout_support;

use layout_support::*;

fn area(rows: usize, extra: &str) -> String {
    let rows: String = (0..rows)
        .map(|i| format!("<Button>row {i}</Button>"))
        .collect();
    format!(
        r#"<View version="0.1" local={{{{ t: "" }}}}><ScrollArea height="sm">{extra}{rows}</ScrollArea><Button>after</Button></View>"#
    )
}

fn top(s: &mut Shown, nth: usize) -> f32 {
    f(s.bounds("Button", nth).origin.y)
}

fn page_keys_home_and_end_move_the_focused_area() {
    let mut s = Shown::open(&area(30, ""), 600., 900.);
    let y0 = top(&mut s, 0);
    s.window(|w, cx| w.focus_next(cx));
    s.press("pagedown");
    let y1 = top(&mut s, 0);
    assert!(
        (y0 - y1 - 144.).abs() <= 1.,
        "a page is 90% of 160 px: {}",
        y0 - y1
    );
    s.press("pageup");
    assert!((top(&mut s, 0) - y0).abs() <= 1., "Page Up comes back");
    s.press("end");
    assert!(s.visible("Button", 29), "End shows the last row");
    assert!(!s.visible("Button", 0), "and hides the first");
    s.press("home");
    assert!(
        (top(&mut s, 0) - y0).abs() <= 1.,
        "Home goes back to the top"
    );
}

fn a_field_keeps_home_and_end() {
    let field = r#"<TextField bind={local.t} placeholder="name" />"#;
    let mut s = Shown::open(&area(30, field), 600., 900.);
    let y0 = top(&mut s, 0);
    s.window(|w, cx| w.focus_next(cx));
    s.press("end");
    assert!((top(&mut s, 0) - y0).abs() <= 1., "the area stays");
}

fn nested_areas_hand_the_wheel_outward_only_at_the_end() {
    let inner: String = (0..20)
        .map(|i| format!("<Button>in {i}</Button>"))
        .collect();
    let outer: String = (0..20)
        .map(|i| format!("<Button>out {i}</Button>"))
        .collect();
    let src = format!(
        r#"<View version="0.1"><ScrollArea height="md"><Button>head</Button><ScrollArea height="xs">{inner}</ScrollArea>{outer}</ScrollArea></View>"#
    );
    let mut s = Shown::open(&src, 600., 900.);
    let (head0, in0) = (top(&mut s, 0), top(&mut s, 1));
    let over = s.eid("Button", 1);
    s.wheel(over, 0., -30.);
    assert!((top(&mut s, 0) - head0).abs() <= 1., "the outer stays");
    assert!(
        (in0 - top(&mut s, 1) - 30.).abs() <= 1.,
        "the inner moves 30 px"
    );
    let over = s.eid("Button", 2);
    s.wheel(over, 0., -5000.);
    assert!(s.visible("Button", 20), "the inner is at its end");
    assert!(
        (top(&mut s, 0) - head0).abs() <= 1.,
        "the outer still stays"
    );
    let over = s.eid("Button", 20);
    s.wheel(over, 0., -100.);
    assert!(head0 - top(&mut s, 0) > 20., "then the outer moves");
}

fn main() {
    run(
        "scroll_keys",
        &[
            (
                "page_keys_home_and_end_move_the_focused_area",
                page_keys_home_and_end_move_the_focused_area,
            ),
            ("a_field_keeps_home_and_end", a_field_keeps_home_and_end),
            (
                "nested_areas_hand_the_wheel_outward_only_at_the_end",
                nested_areas_hand_the_wheel_outward_only_at_the_end,
            ),
        ],
    );
}
