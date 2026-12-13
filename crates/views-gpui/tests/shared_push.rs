// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Headless UI tests for shared state pushed to viewers: a pane redraws when another viewer
//! changes `shared`, with no polling, and two panes on copies of shared state kept in step
//! through the host converge after edits that cross.
//!
//! The UI platform must be created on the main thread (macOS insists), so this file has its
//! own `main` that runs the tests one after another there instead of on harness threads.

use std::{cell::Cell, cell::RefCell, rc::Rc, sync::Arc};

use ui::{
    AnyWindowHandle, AppContext, Bounds, Entity, HeadlessAppContext, Subscription, WindowBounds,
    WindowOptions, assets::AllAssets, px, size, test::TestWindowExt,
};
use views_expr::Value;
use views_gpui::ViewPane;
use views_ir::Limits;
use views_runtime::{DenyAll, Frame, MemoryStore, SharedHandle, SyncedStore};

const CALC: &str = r#"<View version="0.1" shared={{ seats: 25, price: 49 }}>
  <Col class="gap-3 p-4">
    <Stat label="Annual cost" value={currency(shared.seats * shared.price * 12)} />
    <Button onClick={set(shared.price, shared.price + 1)}>Raise price</Button>
  </Col>
</View>"#;

fn context() -> HeadlessAppContext {
    let mut cx = HeadlessAppContext::with_platform(
        ui::platform::current_platform(true).text_system(),
        Arc::new(AllAssets),
        ui::platform::current_headless_renderer,
    );
    cx.update(ui::init);
    cx
}

/// A pane over `store` in a window, after its first frame, with a count of the times it
/// asked for another.
struct Open {
    h: AnyWindowHandle,
    pane: Entity<ViewPane>,
    redraws: Rc<Cell<u32>>,
    _watch: Subscription,
}

fn open(cx: &mut HeadlessAppContext, store: SharedHandle) -> Open {
    let pane = ViewPane::with_host(CALC, Rc::new(DenyAll), store, Limits::default());
    let (h, pane) = cx
        .update(|cx| {
            ui::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds {
                        origin: Default::default(),
                        size: size(px(640.), px(400.)),
                    })),
                    focus: false,
                    show: false,
                    ..Default::default()
                },
                cx,
                |_, cx| cx.new(|_| pane),
            )
        })
        .expect("window");
    frame(cx, h);
    let redraws = Rc::new(Cell::new(0));
    let n = redraws.clone();
    let _watch = cx.update(|cx| cx.observe(&pane, move |_, _| n.set(n.get() + 1)));
    cx.run_until_parked();
    redraws.set(0);
    Open {
        h,
        pane,
        redraws,
        _watch,
    }
}

fn frame(cx: &mut HeadlessAppContext, h: AnyWindowHandle) {
    cx.update_window(h, |_, window, cx| window.render_frame(cx))
        .expect("frame");
}

fn stat(cx: &mut HeadlessAppContext, o: &Open) -> String {
    frame(cx, o.h);
    cx.update(|cx| {
        let p = o.pane.read(cx);
        p.find("Stat")
            .and_then(|id| p.shown(id))
            .unwrap_or_default()
            .to_string()
    })
}

/// Press the view's button the way the pane runs it, and draw the frame that follows.
fn raise_price(cx: &mut HeadlessAppContext, o: &Open) {
    cx.update(|cx| {
        o.pane.update(cx, |p, cx| {
            let id = p.find("Button").expect("button");
            p.runtime()
                .dispatch(id, "onClick", &Frame::root(), Value::Null);
            cx.notify();
        })
    });
    frame(cx, o.h);
}

/// Given two panes on one store, when the first changes shared state, then the second asks
/// for a frame by itself, once, and shows the new value; with nothing changing, neither asks
/// for any.
fn a_pane_redraws_when_another_viewer_changes_shared_state() {
    let mut cx = context();
    let store = MemoryStore::handle();
    let a = open(&mut cx, store.clone());
    let b = open(&mut cx, store.clone());
    cx.run_until_parked();
    assert_eq!((a.redraws.get(), b.redraws.get()), (0, 0), "nothing polls");
    raise_price(&mut cx, &a);
    a.redraws.set(0);
    cx.run_until_parked();
    assert_eq!(b.redraws.get(), 1, "the other viewer asked for a frame");
    assert_eq!(
        a.redraws.get(),
        0,
        "a pane's own write asks for no second frame"
    );
    assert_eq!(stat(&mut cx, &b), "$15,000.00");
}

/// Given a pane that is closed, when the store changes, then nothing is told to it.
fn a_closed_pane_stops_listening() {
    let mut cx = context();
    let store = Rc::new(RefCell::new(MemoryStore::new()));
    let handle: SharedHandle = store.clone();
    let a = open(&mut cx, handle.clone());
    let b = open(&mut cx, handle);
    assert_eq!(store.borrow().listening(), 2);
    cx.update_window(b.h, |_, window, _| window.remove_window())
        .expect("close");
    drop(b);
    cx.run_until_parked();
    raise_price(&mut cx, &a);
    cx.run_until_parked();
    assert_eq!(store.borrow().listening(), 1, "only the open pane listens");
}

/// Hand every write each store made to the other, as a host's sync layer would.
fn pump(stores: &[&Rc<RefCell<SyncedStore>>]) {
    loop {
        let mut moved = false;
        for (i, from) in stores.iter().enumerate() {
            let out = from.borrow_mut().take_outgoing();
            moved |= !out.is_empty();
            for (j, to) in stores.iter().enumerate() {
                if i != j {
                    to.borrow_mut().receive(out.clone());
                }
            }
        }
        if !moved {
            return;
        }
    }
}

/// Given two panes, each on its own copy of shared state, when both edit before hearing each
/// other (one raises the price, the other sets the seats) and the writes are carried across,
/// then each pane redraws by itself and both show the same cost.
fn two_panes_on_linked_copies_converge_after_crossing_edits() {
    let mut cx = context();
    let sa = SyncedStore::handle(1);
    let sb = SyncedStore::handle(2);
    let a = open(&mut cx, sa.clone());
    let b = open(&mut cx, sb.clone());
    pump(&[&sa, &sb]);
    cx.run_until_parked();
    raise_price(&mut cx, &a);
    cx.update(|cx| {
        b.pane.update(cx, |p, cx| {
            p.runtime()
                .set(&["shared".into(), "seats".into()], Value::Num(30.0))
                .expect("set");
            cx.notify();
        })
    });
    frame(&mut cx, b.h);
    cx.run_until_parked();
    a.redraws.set(0);
    b.redraws.set(0);
    pump(&[&sa, &sb]);
    cx.run_until_parked();
    assert_eq!((a.redraws.get(), b.redraws.get()), (1, 1));
    assert_eq!(stat(&mut cx, &a), "$18,000.00");
    assert_eq!(stat(&mut cx, &b), "$18,000.00");
    assert_eq!(sa.borrow().writes(), sb.borrow().writes());
}

const TESTS: &[(&str, fn())] = &[
    (
        "a_pane_redraws_when_another_viewer_changes_shared_state",
        a_pane_redraws_when_another_viewer_changes_shared_state,
    ),
    (
        "a_closed_pane_stops_listening",
        a_closed_pane_stops_listening,
    ),
    (
        "two_panes_on_linked_copies_converge_after_crossing_edits",
        two_panes_on_linked_copies_converge_after_crossing_edits,
    ),
];

fn main() {
    let filter = std::env::args().skip(1).find(|a| !a.starts_with('-'));
    let mut failed = Vec::new();
    let mut ran = 0;
    for (name, test) in TESTS {
        if filter.as_deref().is_some_and(|f| !name.contains(f)) {
            continue;
        }
        ran += 1;
        let ok = std::panic::catch_unwind(test).is_ok();
        println!("test {name} ... {}", if ok { "ok" } else { "FAILED" });
        if !ok {
            failed.push(*name);
        }
    }
    let verdict = if failed.is_empty() { "ok" } else { "FAILED" };
    println!(
        "\ntest result: {verdict}. {} passed; {} failed",
        ran - failed.len(),
        failed.len()
    );
    if !failed.is_empty() {
        std::process::exit(1);
    }
}
