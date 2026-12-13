// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! A frame cut by its budget, on a clock the test moves: the nodes drawn are the first ones in
//! document order, a notice is shown, `truncated()` is true and the writer gets a `limit`
//! warning on the node where the cut fell; the next frame that fits is whole again, and the
//! cut frame keeps the state of the rows it skipped.
//!
//! The UI platform must be created on the main thread, so this file has its own `main`.

mod field_support;
mod runner;

use std::{cell::Cell, rc::Rc};

use field_support::*;
use ui::ElementId;
use views_ir::LimitKind;

/// A clock that moves `step` microseconds every time the pane reads it; a step of 0 stops it.
struct Steps {
    now: Cell<u64>,
    step: Rc<Cell<u64>>,
}

impl FrameClock for Steps {
    fn start(&mut self) {
        self.now.set(0);
    }

    fn elapsed_us(&self) -> u64 {
        self.now.set(self.now.get() + self.step.get());
        self.now.get()
    }
}

/// The view `body` with 8 ms per frame, on a clock that costs `step` µs per node, and the
/// handle that changes the step.
fn open(local: &str, body: &str, step: u64) -> (Shown, Rc<Cell<u64>>) {
    let src = format!("<View version=\"0.1\" local={{{{ {local} }}}}>{body}</View>");
    let limits = Limits::default().with_max_render_us(8_000);
    let mut s = Shown::with_limits(src, limits);
    let handle = Rc::new(Cell::new(step));
    let clock = Steps {
        now: Cell::new(0),
        step: handle.clone(),
    };
    s.update(move |p, _| p.set_clock(Box::new(clock)));
    (s, handle)
}

fn rows(n: usize) -> String {
    (0..n).map(|i| format!("<Text>row {i}</Text>")).collect()
}

fn truncated(s: &mut Shown) -> bool {
    s.read(|p, _| p.truncated())
}

fn notice(s: &mut Shown) -> bool {
    let id = ElementId::Name("budget-notice".into());
    s.window(move |w, _| w.try_find(id).is_some())
}

fn limits(s: &mut Shown) -> Vec<Diagnostic> {
    (s.diagnostics().into_iter())
        .filter(|d| d.code == "limit")
        .collect()
}

/// Given 40 texts on a clock that costs 1 ms a node, when the frame is drawn, then the texts
/// drawn are the first ones in document order and none after; the notice is shown,
/// `truncated()` is true, and one `limit` warning sits on the first text not drawn.
fn a_cut_frame_draws_a_prefix_and_says_where_it_was_cut() {
    let (mut s, _) = open("n: 0", &rows(40), 1_000);
    let drawn: Vec<bool> = (0..40).map(|i| s.is_drawn("Text", i)).collect();
    let first = drawn.iter().take_while(|d| **d).count();
    assert!(first > 0 && first < 40, "drew {first} of 40");
    assert!(drawn[first..].iter().all(|d| !d), "a prefix: {drawn:?}");
    assert!(truncated(&mut s));
    assert!(notice(&mut s), "the notice is shown");
    let cut = limits(&mut s);
    assert_eq!(cut.len(), 1, "{cut:?}");
    assert_eq!(cut[0].node, Some(s.node("Text", first)));
    assert!(
        cut[0].message.contains("longer than 8 ms"),
        "{}",
        cut[0].message
    );
}

/// Given a frame cut by the clock, when the next frames run on a clock that stays inside the
/// budget, then every text is drawn, `truncated()` is false, and the notice and the warning
/// are gone.
fn the_next_frame_after_a_cut_is_whole() {
    let (mut s, step) = open("n: 0", &rows(40), 1_000);
    assert!(truncated(&mut s));
    step.set(0);
    s.set("local.n", Value::Num(1.0));
    assert!((0..40).all(|i| s.is_drawn("Text", i)));
    assert!(!truncated(&mut s));
    assert!(!notice(&mut s));
    assert!(limits(&mut s).is_empty());
}

/// Given 40 texts on a fast clock, when they are drawn, then nothing is cut.
fn a_fast_frame_is_not_cut() {
    let (mut s, _) = open("n: 0", &rows(40), 0);
    assert!((0..40).all(|i| s.is_drawn("Text", i)));
    assert!(!truncated(&mut s));
    assert!(!notice(&mut s));
    assert!(limits(&mut s).is_empty());
}

/// Given more elements than a frame may build, when it is drawn, then the warning says the
/// count, not the clock, ran out.
fn a_frame_cut_by_its_count_says_so() {
    let src = format!("<View version=\"0.1\">{}</View>", rows(40));
    let limits_ = Limits::default().with_max_render_elements(11);
    let mut s = Shown::with_limits(src, limits_);
    assert!(truncated(&mut s));
    let cut = limits(&mut s);
    assert_eq!(cut.len(), 1, "{cut:?}");
    assert_eq!(cut[0].node, Some(s.node("Text", 10)));
    assert!(
        cut[0].message.contains("more than 11 elements"),
        "{}",
        cut[0].message
    );
}

/// Given a `For` of 30 rows each holding a text field, when one frame is cut before the last
/// rows and the next is whole, then every row still has its field state, and what was typed
/// in a row stays.
fn a_cut_frame_keeps_the_state_of_skipped_rows() {
    let names: Vec<String> = (0..30).map(|i| format!("\"r{i}\"")).collect();
    let local = format!("rows: [{}]", names.join(", "));
    let body = "<For each={local.rows} as=\"row\"><TextField bind={row} /></For>";
    let (mut s, step) = open(&local, body, 0);
    let held = |s: &mut Shown| s.read(|p, _| p.state_count());
    assert_eq!(held(&mut s), 30);
    s.write("TextField", 0, "typed");
    step.set(1_000);
    s.update(|_, _| ());
    assert!(truncated(&mut s));
    assert_eq!(held(&mut s), 30, "the cut frame dropped no row's state");
    step.set(0);
    s.update(|_, _| ());
    assert!(!truncated(&mut s));
    assert_eq!(held(&mut s), 30);
    let id = s.node("TextField", 0);
    let first = s.read(move |p, cx| p.input(id).map(|i| i.read(cx).value().to_string()));
    assert_eq!(first.as_deref(), Some("typed"));
}

/// Given a keyed `For` of 30 rows each holding a text field, on a clock that cuts every
/// frame inside the list, when a row past the cut and one before it leave the list, then
/// their field state goes while the rows still in the list keep theirs: a view cut on every
/// frame does not hold the state of rows that are gone.
fn a_view_cut_on_every_frame_drops_the_state_of_rows_that_left() {
    let names: Vec<String> = (0..30).map(|i| format!("\"r{i}\"")).collect();
    let local = format!("rows: [{}]", names.join(", "));
    let body = "<For each={local.rows} as=\"row\" key={row}><TextField bind={row} /></For>";
    let (mut s, step) = open(&local, body, 0);
    let held = |s: &mut Shown| s.read(|p, _| p.state_count());
    assert_eq!(held(&mut s), 30);
    step.set(1_000);
    s.update(|_, _| ());
    assert!(truncated(&mut s));
    assert_eq!(held(&mut s), 30);
    let left: Vec<&str> = (0..30)
        .filter(|i| *i != 1 && *i != 25)
        .map(|i| names[i].trim_matches('"'))
        .collect();
    s.set("local.rows", list(&left));
    assert!(truncated(&mut s), "still cut");
    assert_eq!(held(&mut s), 28, "the rows that left took their state");
}

/// Given a frame cut by the clock and then a whole one, when the host reads the frame report,
/// then it gives the budgets, the build time and elements of each frame and whether it was cut;
/// the cut's warning says it is a render limit.
fn the_host_reads_what_a_frame_cost() {
    let (mut s, step) = open("n: 0", &rows(40), 1_000);
    let r = s.read(|p, _| p.frame_report());
    assert!(r.truncated);
    assert_eq!((r.budget_us, r.budget_elements), (8_000, 10_000));
    assert!(r.build_us > 8_000, "{r:?}");
    assert!(r.elements > 0 && r.elements < 42, "{r:?}");
    assert_eq!(limits(&mut s)[0].limit, Some(LimitKind::Render));
    step.set(0);
    s.set("local.n", Value::Num(1.0));
    let r = s.read(|p, _| p.frame_report());
    assert!(!r.truncated);
    assert!(r.elements >= 41, "{r:?}");
    assert_eq!(r.build_us, s.read(|p, _| p.build_us()));
}

fn main() {
    runner::run(
        "budget_cut",
        &[
            (
                "the_host_reads_what_a_frame_cost",
                the_host_reads_what_a_frame_cost,
            ),
            (
                "a_cut_frame_draws_a_prefix_and_says_where_it_was_cut",
                a_cut_frame_draws_a_prefix_and_says_where_it_was_cut,
            ),
            (
                "the_next_frame_after_a_cut_is_whole",
                the_next_frame_after_a_cut_is_whole,
            ),
            ("a_fast_frame_is_not_cut", a_fast_frame_is_not_cut),
            (
                "a_frame_cut_by_its_count_says_so",
                a_frame_cut_by_its_count_says_so,
            ),
            (
                "a_cut_frame_keeps_the_state_of_skipped_rows",
                a_cut_frame_keeps_the_state_of_skipped_rows,
            ),
            (
                "a_view_cut_on_every_frame_drops_the_state_of_rows_that_left",
                a_view_cut_on_every_frame_drops_the_state_of_rows_that_left,
            ),
        ],
    );
}
