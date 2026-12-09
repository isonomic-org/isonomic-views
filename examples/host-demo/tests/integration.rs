// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! End-to-end tests of the demo app through the public surface only: every order approved in
//! turn, a call the app refuses, hundreds of orders, a long session of new orders and
//! approvals, streaming the view into a pane with the app's host, and the frame budget on a
//! pretend clock. Every pane here runs on a stopped or pretend clock, so no case reads real
//! time.
//!
//! Like `smoke.rs`, this file has its own `main`: the UI platform must be created on the main
//! thread. Cases marked ignored run with `--ignored`; each names the issue it shows.

use std::{
    cell::Cell,
    panic::{self, AssertUnwindSafe},
    rc::Rc,
    sync::Arc,
};

use ui::{
    AnyWindowHandle, AppContext, Bounds, Entity, HeadlessAppContext, WindowBounds, WindowOptions,
    assets::AllAssets,
    px, size,
    test::{TestQueryExt, TestWindowExt},
};
use views_gpui::{FrameClock, Host, Limits, MemoryStore, Severity, Value, ViewPane};
use views_host_demo::{DemoApp, Order, OrdersHost, VIEW};

struct Demo {
    cx: HeadlessAppContext,
    h: AnyWindowHandle,
    app: Entity<DemoApp>,
}

fn context() -> HeadlessAppContext {
    let mut cx = HeadlessAppContext::with_platform(
        ui::platform::current_platform(true).text_system(),
        Arc::new(AllAssets),
        ui::platform::current_headless_renderer,
    );
    cx.update(ui::init);
    cx
}

fn window_options(w: f32, h: f32) -> WindowOptions {
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds {
            origin: Default::default(),
            size: size(px(w), px(h)),
        })),
        focus: false,
        show: false,
        ..Default::default()
    }
}

fn order(id: impl Into<String>, total: f64) -> Order {
    Order {
        id: id.into(),
        customer: "Test".into(),
        total,
    }
}

impl Demo {
    fn with(host: OrdersHost) -> Demo {
        let mut cx = context();
        let host = Rc::new(host);
        let (h, app) = cx
            .update(|cx| {
                cx.set_reduce_motion(true);
                ui::open_window(window_options(720., 640.), cx, |_, cx| {
                    let app = cx.new(|cx| DemoApp::new(host, cx));
                    // Every frame, the first included, is timed on a stopped clock, so a
                    // busy machine never cuts one.
                    let pane = app.read(cx).pane().clone();
                    pane.update(cx, |p, _| p.set_clock(Box::new(PretendClock::stopped())));
                    app
                })
            })
            .expect("window");
        let mut d = Demo { cx, h, app };
        d.frames();
        d
    }

    fn frames(&mut self) {
        for _ in 0..4 {
            self.cx
                .update_window(self.h, |_, window, cx| window.render_frame(cx))
                .expect("frame");
            self.cx.run_until_parked();
        }
    }

    fn pane(&mut self) -> Entity<ViewPane> {
        let app = self.app.clone();
        self.cx.update(|cx| app.read(cx).pane().clone())
    }

    fn host(&mut self) -> Rc<OrdersHost> {
        let app = self.app.clone();
        self.cx.update(|cx| app.read(cx).host().clone())
    }

    fn state(&mut self, path: &str) -> Value {
        let pane = self.pane();
        self.cx.update(|cx| pane.read(cx).state(path))
    }

    fn len(&mut self, path: &str) -> usize {
        self.state(path).as_list().map_or(0, <[Value]>::len)
    }

    fn labelled(&mut self, label: &str) -> usize {
        self.cx
            .update_window(self.h, |_, window, _| window.find_all_by_label(label).len())
            .expect("window")
    }

    /// Press the first element labelled `label`; false when there is none.
    fn press_label(&mut self, label: &str) -> bool {
        let target = self
            .cx
            .update_window(self.h, |_, window, _| {
                window
                    .find_all_by_label(label)
                    .first()
                    .and_then(|e| e.path().last().cloned())
            })
            .expect("window");
        let Some(target) = target else {
            return false;
        };
        self.cx
            .update_window(self.h, |_, window, cx| window.click(target, cx))
            .expect("window");
        self.frames();
        true
    }

    fn press(&mut self, id: &'static str) {
        self.cx
            .update_window(self.h, |_, window, cx| window.click(id, cx))
            .expect("window");
        self.frames();
    }

    fn log(&mut self) -> Vec<String> {
        let app = self.app.clone();
        self.cx.update(|cx| app.read(cx).log().to_vec())
    }

    fn errors(&mut self) -> Vec<String> {
        let pane = self.pane();
        self.cx.update(|cx| {
            pane.read(cx)
                .diagnostics()
                .into_iter()
                .filter(|d| d.severity == Severity::Error)
                .map(|d| format!("{}: {}", d.code, d.message))
                .collect()
        })
    }

    fn shown_texts(&mut self) -> Vec<String> {
        let pane = self.pane();
        self.cx.update(|cx| {
            let p = pane.read(cx);
            let doc = p.runtime().doc();
            doc.preorder()
                .into_iter()
                .filter_map(|id| p.shown(id).map(String::from))
                .collect()
        })
    }

    /// Give the pane a pretend clock and draw again.
    fn use_clock(&mut self, clock: PretendClock) {
        let pane = self.pane();
        self.cx.update(|cx| {
            pane.update(cx, |p, cx| {
                p.set_clock(Box::new(clock));
                cx.notify();
            })
        });
        self.frames();
    }

    fn truncated(&mut self) -> bool {
        let pane = self.pane();
        self.cx.update(|cx| pane.read(cx).truncated())
    }
}

/// A frame clock that never reads real time: each check adds `step` microseconds.
struct PretendClock {
    now: Cell<u64>,
    step: u64,
}

impl PretendClock {
    fn stopped() -> PretendClock {
        PretendClock {
            now: Cell::new(0),
            step: 0,
        }
    }

    fn ticking(step: u64) -> PretendClock {
        PretendClock {
            now: Cell::new(0),
            step,
        }
    }
}

/// Put a pane on a stopped clock before its first frame.
fn stopped(mut pane: ViewPane) -> ViewPane {
    pane.set_clock(Box::new(PretendClock::stopped()));
    pane
}

impl FrameClock for PretendClock {
    fn start(&mut self) {
        self.now.set(0);
    }

    fn elapsed_us(&self) -> u64 {
        self.now.set(self.now.get() + self.step);
        self.now.get()
    }
}

fn every_order_approved_in_turn_empties_the_list() {
    let mut d = Demo::with(OrdersHost::sample());
    for n in (0..3).rev() {
        assert!(
            d.press_label("Approve"),
            "an Approve button with {} open",
            n + 1
        );
        assert_eq!(d.len("data.orders"), n);
    }
    assert!(!d.press_label("Approve"), "no button is left");
    assert_eq!(d.host().approved(), ["A-1001", "A-1002", "A-1003"]);
    assert_eq!(d.len("shared.approved"), 3);
    assert_eq!(d.log().len(), 3);
    let texts = d.shown_texts().join(" | ");
    assert!(texts.contains("Nothing waits for approval."), "{texts}");
    assert!(d.errors().is_empty(), "{:?}", d.errors());
}

/// The order is approved elsewhere before the reader presses: the app refuses the call.
fn a_refused_call_shows_the_error_and_runs_nothing_after_it() {
    let mut d = Demo::with(OrdersHost::sample());
    let host = d.host();
    let args = Value::map(
        [("id".to_string(), Value::str("A-1001"))]
            .into_iter()
            .collect(),
    );
    assert!(host.call("approve", &args).is_ok());
    // The app did not tell the view, so the row is still there.
    assert_eq!(d.len("data.orders"), 3);
    assert!(d.press_label("Approve"));
    let err = d.state("request.approve.error").to_text();
    assert!(err.contains("no open order A-1001"), "error: {err:?}");
    assert_eq!(
        d.len("shared.approved"),
        0,
        "the actions after a failed call do not run"
    );
    assert_eq!(d.state("local.last"), Value::str(""));
    assert_eq!(
        d.log()
            .last()
            .map(String::as_str)
            .map(|l| l.starts_with("call approve")),
        Some(true)
    );
    let texts = d.shown_texts().join(" | ");
    assert!(
        texts.contains("no open order A-1001"),
        "the callout shows the error: {texts}"
    );
    // The app catches up; the next press works and the error goes.
    let pane = d.pane();
    d.cx.update(|cx| pane.update(cx, |p, cx| p.reload_data(Some("orders"), cx)));
    d.frames();
    assert!(d.press_label("Approve"));
    assert_eq!(d.host().approved(), ["A-1001", "A-1002"]);
    assert_eq!(d.state("request.approve.error"), Value::Null);
}

fn hundreds_of_orders_render_within_the_limits() {
    let orders: Vec<Order> = (0..800)
        .map(|i| order(format!("C-{i:04}"), i as f64))
        .collect();
    let mut d = Demo::with(OrdersHost::with_orders(orders));

    // With all the time in the world, every row the list limit allows is drawn and nothing
    // is cut.
    d.use_clock(PretendClock::stopped());
    let buttons = d.labelled("Approve");
    let texts = d.shown_texts().join(" | ");
    eprintln!(
        "800 orders, stopped clock: {buttons} rows, truncated {}",
        d.truncated()
    );
    assert!(!d.truncated(), "nothing is cut without a slow frame");
    assert_eq!(
        buttons,
        Limits::default().max_list,
        "rows drawn up to the list limit"
    );
    assert!(texts.starts_with("Open orders | 800 |"), "{texts}");

    // When every check costs a millisecond, the frame budget runs out: part of the view is
    // hidden and the reader is told.
    d.use_clock(PretendClock::ticking(1_000));
    let slow_buttons = d.labelled("Approve");
    let slow_texts = d.shown_texts().join(" | ");
    eprintln!(
        "800 orders, slow clock: {slow_buttons} rows, truncated {}",
        d.truncated()
    );
    // The pane shows its notice whenever this flag is set.
    assert!(d.truncated(), "a slow frame is cut");
    assert!(
        slow_buttons < buttons,
        "{slow_buttons} rows drawn in a slow frame"
    );
    assert!(
        slow_texts.starts_with("Open orders | 800 |"),
        "{slow_texts}"
    );

    d.use_clock(PretendClock::stopped());
    assert!(d.press_label("Approve"));
    assert_eq!(d.host().approved(), ["C-0000"]);
}

fn a_long_session_of_new_orders_and_approvals_stays_flat() {
    let mut d = Demo::with(OrdersHost::sample());
    let pane = d.pane();
    let mut held = Vec::new();
    for round in 0..120 {
        d.press("new-order");
        assert!(d.press_label("Approve"));
        if round % 20 == 19 {
            // Held component state, rows drawn and texts shown: none may grow while the
            // number of open orders stays the same.
            let state = d.cx.update(|cx| pane.read(cx).state_count());
            held.push((state, d.labelled("Approve"), d.shown_texts().len()));
        }
    }
    eprintln!("(held states, rows, texts) every 20 rounds: {held:?}");
    assert_eq!(d.len("data.orders"), 3);
    assert_eq!(d.len("shared.approved"), 120);
    assert_eq!(d.log().len(), 120);
    assert!(d.errors().is_empty(), "{:?}", d.errors());
    assert_eq!(held[0].1, 3, "one row per open order: {held:?}");
    assert!(
        held.iter().all(|&n| n == held[0]),
        "held state, rows or texts grow across the session: {held:?}"
    );
}

/// The app streams the view into a pane with its host, the way a chat shows a view being
/// written, and the result matches the view given whole.
fn streaming_the_view_with_the_apps_host_matches_the_whole() {
    let mut cx = context();
    let host: Rc<dyn Host> = Rc::new(OrdersHost::sample());
    let h2 = host.clone();
    let (h, pane) = cx
        .update(|cx| {
            ui::open_window(window_options(720., 640.), cx, |_, cx| {
                cx.new(|_| {
                    stopped(ViewPane::with_host(
                        "",
                        h2,
                        MemoryStore::handle(),
                        Limits::default(),
                    ))
                })
            })
        })
        .expect("window");
    let mut i = 0;
    let mut step = 1;
    while i < VIEW.len() {
        let mut j = (i + step).min(VIEW.len());
        while !VIEW.is_char_boundary(j) {
            j += 1;
        }
        let chunk = &VIEW[i..j];
        cx.update(|cx| pane.update(cx, |p, cx| p.append(chunk, cx)));
        cx.update_window(h, |_, window, cx| window.render_frame(cx))
            .expect("frame");
        i = j;
        step = step % 13 + 1;
    }
    cx.run_until_parked();
    let (streamed, ids) = cx.update(|cx| {
        let p = pane.read(cx);
        let doc = p.runtime().doc();
        let shown: Vec<String> = doc
            .preorder()
            .into_iter()
            .filter_map(|id| p.shown(id).map(String::from))
            .collect();
        (shown, doc.preorder())
    });
    let whole = cx
        .update(|cx| {
            ui::open_window(window_options(720., 640.), cx, |_, cx| {
                cx.new(|_| {
                    stopped(ViewPane::with_host(
                        VIEW,
                        host,
                        MemoryStore::handle(),
                        Limits::default(),
                    ))
                })
            })
        })
        .expect("window");
    cx.update_window(whole.0, |_, window, cx| window.render_frame(cx))
        .expect("frame");
    let expected: Vec<String> = cx.update(|cx| {
        let p = whole.1.read(cx);
        let doc = p.runtime().doc();
        doc.preorder()
            .into_iter()
            .filter_map(|id| p.shown(id).map(String::from))
            .collect()
    });
    assert_eq!(streamed, expected);
    assert!(!ids.is_empty());
    let loads = cx.update(|cx| {
        pane.read(cx)
            .state("data.orders")
            .as_list()
            .map_or(0, <[Value]>::len)
    });
    assert_eq!(loads, 3, "data was read while streaming");
}

/// Two windows of the app, each with its own view and host, do not see each other's state.
fn two_apps_side_by_side_keep_their_own_state() {
    let mut a = Demo::with(OrdersHost::sample());
    let mut b = Demo::with(OrdersHost::sample());
    assert!(a.press_label("Approve"));
    assert_eq!(a.len("shared.approved"), 1);
    assert_eq!(b.len("shared.approved"), 0);
    assert_eq!(b.len("data.orders"), 3);
}

type Case = (&'static str, fn());

const CASES: &[Case] = &[
    (
        "every_order_approved_in_turn_empties_the_list",
        every_order_approved_in_turn_empties_the_list,
    ),
    (
        "a_refused_call_shows_the_error_and_runs_nothing_after_it",
        a_refused_call_shows_the_error_and_runs_nothing_after_it,
    ),
    (
        "hundreds_of_orders_render_within_the_limits",
        hundreds_of_orders_render_within_the_limits,
    ),
    (
        "a_long_session_of_new_orders_and_approvals_stays_flat",
        a_long_session_of_new_orders_and_approvals_stays_flat,
    ),
    (
        "streaming_the_view_with_the_apps_host_matches_the_whole",
        streaming_the_view_with_the_apps_host_matches_the_whole,
    ),
    (
        "two_apps_side_by_side_keep_their_own_state",
        two_apps_side_by_side_keep_their_own_state,
    ),
];

/// Cases that show an open issue: run with `--ignored`.
const IGNORED: &[(&str, &str, fn())] = &[];

fn main() {
    let ignored = std::env::args().any(|a| a == "--ignored");
    let filter = std::env::args().skip(1).find(|a| !a.starts_with('-'));
    let mut failed = Vec::new();
    let mut ran = 0;
    let cases: Vec<(&str, fn())> = if ignored {
        IGNORED.iter().map(|(n, _, f)| (*n, *f)).collect()
    } else {
        for (name, issue, _) in IGNORED {
            println!("test {name} ... ignored, {issue}");
        }
        CASES.to_vec()
    };
    for (name, case) in cases {
        if filter.as_deref().is_some_and(|f| !name.contains(f)) {
            continue;
        }
        ran += 1;
        match panic::catch_unwind(AssertUnwindSafe(case)) {
            Ok(()) => println!("test {name} ... ok"),
            Err(_) => {
                println!("test {name} ... FAILED");
                failed.push(name);
            }
        }
    }
    println!(
        "\ntest result: {} passed; {} failed",
        ran - failed.len(),
        failed.len()
    );
    if !failed.is_empty() {
        std::process::exit(1);
    }
}
