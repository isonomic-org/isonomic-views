// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! What one frame holds: the pane's budget, a count of elements that cuts a view at the same
//! place on every machine with the clock only as a guard against a frame that would hold the
//! app up; one press per button between frames; and what a view shows when a limit cut a
//! list or stopped a value. The clock here never moves, so no case depends on how fast the
//! machine is.
//!
//! Like `live.rs`, this file has its own `main`: the UI platform must be created on the main
//! thread.

#[path = "layout_support/mod.rs"]
mod layout_support;

use std::rc::Rc;

use layout_support::{Shown, run};
use ui::{Modifiers, MouseButton, MouseDownEvent, MouseUpEvent, PlatformInput};
use views_expr::Value;
use views_gpui::{FrameClock, ViewPane};
use views_ir::Limits;
use views_runtime::{DenyAll, FixtureHost, Frame, Host, MemoryStore};

/// A clock that never moves.
struct Stopped;

impl FrameClock for Stopped {
    fn start(&mut self) {}

    fn elapsed_us(&self) -> u64 {
        0
    }
}

fn open(src: String, limits: Limits) -> Shown {
    open_with(src, limits, Rc::new(DenyAll))
}

fn open_with(src: String, limits: Limits, host: Rc<dyn Host>) -> Shown {
    Shown::with(
        move || {
            let mut pane = ViewPane::with_host(&src, host, MemoryStore::handle(), limits);
            pane.set_clock(Box::new(Stopped));
            pane
        },
        720.,
        640.,
    )
}

fn truncated(s: &mut Shown) -> bool {
    let pane = s.pane.clone();
    s.cx.update(|cx| pane.read(cx).truncated())
}

/// Given 40 texts and room for 21 elements (the view and 20 texts),
/// when the view is drawn on a clock that never moves, then exactly the first 20 texts show
/// and the pane says it cut the view.
fn the_element_count_cuts_at_the_same_place_every_time() {
    let src = format!(
        r#"<View version="0.1">{}</View>"#,
        (0..40)
            .map(|i| format!("<Text>row {i}</Text>"))
            .collect::<String>()
    );
    let mut s = open(
        src,
        Limits {
            max_render_elements: 21,
            ..Limits::default()
        },
    );
    assert!(truncated(&mut s));
    let drawn = (0..40).filter(|i| s.shown("Text", *i).is_some()).count();
    assert_eq!(drawn, 20);
    assert_eq!(s.shown("Text", 19).as_deref(), Some("row 19"));
}

/// Given a list as long as the list limit, each row two texts and a
/// button, when it is drawn with the default limits, then nothing is cut: the element
/// budget holds every list the list limit lets through.
fn a_list_at_the_list_limit_draws_in_full() {
    let n = Limits::default().max_list;
    let src = format!(
        r#"<View version="0.1"><Col class="gap-3 p-4"><For each={{range({n})}} as="i"><Row class="gap-2 items-center"><Text class="flex-1">Order {{i}}</Text><Text>{{currency(i * 10, "USD", 0)}}</Text><Button variant="primary">Approve</Button></Row></For></Col></View>"#
    );
    let mut s = open(src, Limits::default());
    assert!(!truncated(&mut s), "the view hid a part of itself");
    let frames = s.loop_frames(0);
    assert_eq!(frames.len(), n);
    let button = s.node("Button", 0);
    let last = s.eid_of(button, frames.last().expect("rows"));
    assert!(s.snap(last).is_some(), "the last row's button was drawn");
}

/// The defaults: the element budget is larger than a full list of
/// rows needs, and the clock's guard is far above one frame's usual build time.
fn the_default_budget() {
    let l = Limits::default();
    assert_eq!(l.max_render_elements, 10_000);
    assert_eq!(l.max_render_us, 50_000);
    assert!(l.max_render_elements >= l.max_list * 8);
}

/// Limits saved before the element budget existed still read, with
/// the default budget.
fn limits_without_the_element_budget_still_read() {
    let mut v = serde_json::to_value(Limits::default()).expect("json");
    v.as_object_mut()
        .expect("object")
        .remove("max_render_elements");
    let back: Limits = serde_json::from_value(v).expect("reads");
    assert_eq!(back, Limits::default());
}

/// Given a button that counts its presses, when two presses reach it
/// before the view has drawn again, then only the first counts; presses with a frame
/// between them (a double click) each count.
fn a_second_press_before_the_next_frame_is_dropped() {
    let src = r#"<View version="0.1" local={{ n: 0 }}><Button onClick={set(local.n, local.n + 1)}>Add</Button></View>"#;
    let mut s = open(src.to_string(), Limits::default());
    let at = s.bounds("Button", 0).center();
    s.window(move |w, cx| {
        for _ in 0..2 {
            let down = PlatformInput::MouseDown(MouseDownEvent {
                button: MouseButton::Left,
                position: at,
                modifiers: Modifiers::default(),
                click_count: 1,
                first_mouse: false,
            });
            let up = PlatformInput::MouseUp(MouseUpEvent {
                button: MouseButton::Left,
                position: at,
                modifiers: Modifiers::default(),
                click_count: 1,
            });
            w.dispatch_event(down, cx);
            w.dispatch_event(up, cx);
        }
    });
    assert_eq!(s.get(&["local", "n"]), Value::Num(1.0), "one press counted");
    s.double_click_at(at);
    assert_eq!(s.get(&["local", "n"]), Value::Num(3.0), "a frame between");
}

/// Given a button that counts its presses, when the host presses it
/// twice with no frame between, then both count: only the reader's clicks wait for a frame.
fn a_host_press_always_runs() {
    let src = r#"<View version="0.1" local={{ n: 0 }}><Button onClick={set(local.n, local.n + 1)}>Add</Button></View>"#;
    let mut s = open(src.to_string(), Limits::default());
    let (pane, button) = (s.pane.clone(), s.node("Button", 0));
    s.cx.update(|cx| {
        pane.update(cx, |p, cx| {
            p.press(button, cx);
            p.press(button, cx);
        })
    });
    assert_eq!(s.get(&["local", "n"]), Value::Num(2.0));
}

/// `n` orders of the host, each with a total.
fn orders(n: usize) -> Rc<dyn Host> {
    let items = (0..n)
        .map(|i| {
            Value::map(
                [
                    ("id".to_string(), Value::str(format!("C-{i}"))),
                    ("total".to_string(), Value::Num(10.0)),
                ]
                .into(),
            )
        })
        .collect();
    Rc::new(FixtureHost::default().with_data("orders", Value::list(items)))
}

/// Given 10,000 orders from the host, when a list shows them and a
/// Stat sums them, then the list shows the first 500 and says so under them, and the sum
/// is worked out within the default step limit.
fn a_long_list_says_it_is_cut_and_its_sum_is_worked_out() {
    let src = r#"<View version="0.1"><Stat label="Open value" value={sum(data.orders, o => o.total)} /><For each={data.orders} as="o"><Text>{o.id}</Text></For></View>"#;
    let mut s = open_with(src.to_string(), Limits::default(), orders(10_000));
    assert_eq!(s.shown("Stat", 0).as_deref(), Some("100000"));
    assert_eq!(
        s.shown("For", 0).as_deref(),
        Some("Showing the first 500 of 10,000.")
    );
    assert_eq!(s.loop_frames(0).len(), 500);
}

/// Given a list the list limit holds, when it is drawn, then nothing
/// is said under it.
fn a_whole_list_says_nothing() {
    let src =
        r#"<View version="0.1"><For each={data.orders} as="o"><Text>{o.id}</Text></For></View>"#;
    let mut s = open_with(src.to_string(), Limits::default(), orders(500));
    assert_eq!(s.shown("For", 0), None);
}

/// Given a Stat whose value runs out of expression steps and one
/// whose value is merely null, when they are drawn, then the first says it could not be
/// worked out and the second shows only its dash.
fn a_stat_whose_value_failed_says_so() {
    let src = r#"<View version="0.1"><Stat label="Total" value={sum(data.orders, o => o.total)} /><Stat label="None" value={null} /></View>"#;
    let tight = Limits {
        max_expr_steps: 100,
        ..Limits::default()
    };
    let mut s = open_with(src.to_string(), tight, orders(200));
    let pane = s.pane.clone();
    let (failed, plain) = (s.node("Stat", 0), s.node("Stat", 1));
    let ids = s.cx.update(|cx| {
        let p = pane.read(cx);
        [failed, plain].map(|id| p.stat_failed_id(id, &Frame::root()))
    });
    let [failed_note, plain_note] = ids;
    assert!(s.snap(failed_note).is_some(), "the failed value says so");
    assert!(
        s.snap(plain_note).is_none(),
        "a null value says nothing more"
    );
    assert_eq!(s.shown("Stat", 0).as_deref(), Some("\u{2013}"));
}

fn main() {
    run(
        "budget",
        &[
            (
                "the_element_count_cuts_at_the_same_place_every_time",
                the_element_count_cuts_at_the_same_place_every_time,
            ),
            (
                "a_list_at_the_list_limit_draws_in_full",
                a_list_at_the_list_limit_draws_in_full,
            ),
            ("the_default_budget", the_default_budget),
            (
                "limits_without_the_element_budget_still_read",
                limits_without_the_element_budget_still_read,
            ),
            (
                "a_second_press_before_the_next_frame_is_dropped",
                a_second_press_before_the_next_frame_is_dropped,
            ),
            ("a_host_press_always_runs", a_host_press_always_runs),
            (
                "a_long_list_says_it_is_cut_and_its_sum_is_worked_out",
                a_long_list_says_it_is_cut_and_its_sum_is_worked_out,
            ),
            ("a_whole_list_says_nothing", a_whole_list_says_nothing),
            (
                "a_stat_whose_value_failed_says_so",
                a_stat_whose_value_failed_says_so,
            ),
        ],
    );
}
