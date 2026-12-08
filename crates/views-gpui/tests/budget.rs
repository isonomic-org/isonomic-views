// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The pane's budget per frame: a count of elements that cuts a view at the same place on
//! every machine, with the clock only as a guard against a frame that would hold the app up.
//! The clock here never moves, so no case depends on how fast the machine is.
//!
//! Like `live.rs`, this file has its own `main`: the UI platform must be created on the main
//! thread.

#[path = "layout_support/mod.rs"]
mod layout_support;

use std::rc::Rc;

use layout_support::{Shown, run};
use views_gpui::{FrameClock, ViewPane};
use views_ir::Limits;
use views_runtime::{DenyAll, MemoryStore};

/// A clock that never moves.
struct Stopped;

impl FrameClock for Stopped {
    fn start(&mut self) {}

    fn elapsed_us(&self) -> u64 {
        0
    }
}

fn open(src: String, limits: Limits) -> Shown {
    Shown::with(
        move || {
            let mut pane =
                ViewPane::with_host(&src, Rc::new(DenyAll), MemoryStore::handle(), limits);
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
        ],
    );
}
