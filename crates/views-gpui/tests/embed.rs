// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The surface an app uses on a pane: events for what actions did, a request the host
//! answers later, state written from outside, and two panes over one shared store.
//!
//! Like `live.rs`, this file has its own `main`: the UI platform must be created on the main
//! thread.

use std::{cell::RefCell, rc::Rc, sync::Arc};

use ui::{
    AnyWindowHandle, AppContext, Bounds, Entity, HeadlessAppContext, WindowBounds, WindowOptions,
    assets::AllAssets,
    px, size,
    test::{TestQueryExt, TestWindowExt},
};
use views_gpui::{
    Effect, FixtureHost, Host, HostError, Limits, MemoryStore, SharedHandle, Value, ViewEvent,
    ViewPane,
};

const SRC: &str = r#"<View version="0.1" local={{ rows: null }} shared={{ count: 0 }}>
  <Text>{shared.count} counted</Text>
  <If when={request.orders.pending}><Text>Loading</Text></If>
  <Text>{len(local.rows)} rows</Text>
</View>"#;

struct Shown {
    cx: HeadlessAppContext,
    h: AnyWindowHandle,
    panes: Vec<Entity<ViewPane>>,
    events: Rc<RefCell<Vec<Vec<Effect>>>>,
}

impl Shown {
    /// `n` panes of the same view in one window, over one store.
    fn with(host: Rc<dyn Host>, n: usize) -> Shown {
        let mut cx = HeadlessAppContext::with_platform(
            ui::platform::current_platform(true).text_system(),
            Arc::new(AllAssets),
            ui::platform::current_headless_renderer,
        );
        cx.update(ui::init);
        let store: SharedHandle = MemoryStore::handle();
        let events: Rc<RefCell<Vec<Vec<Effect>>>> = Rc::default();
        let panes: Rc<RefCell<Vec<Entity<ViewPane>>>> = Rc::default();
        let (out, seen) = (panes.clone(), events.clone());
        let (h, _) = cx
            .update(|cx| {
                ui::open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(Bounds {
                            origin: Default::default(),
                            size: size(px(480.), px(400.)),
                        })),
                        focus: false,
                        show: false,
                        ..Default::default()
                    },
                    cx,
                    move |_, cx| {
                        cx.new(|cx| {
                            let list: Vec<Entity<ViewPane>> = (0..n)
                                .map(|_| {
                                    let (host, store) = (host.clone(), store.clone());
                                    cx.new(|_| {
                                        ViewPane::with_host(SRC, host, store, Limits::default())
                                    })
                                })
                                .collect();
                            for pane in &list {
                                let seen = seen.clone();
                                cx.subscribe(pane, move |_: &mut Panes, _, e: &ViewEvent, _| {
                                    let ViewEvent::Acted(effects) = e else { return };
                                    seen.borrow_mut().push(effects.clone());
                                })
                                .detach();
                            }
                            out.borrow_mut().extend(list.iter().cloned());
                            Panes(list)
                        })
                    },
                )
            })
            .expect("window");
        let panes = panes.borrow().clone();
        let mut s = Shown {
            cx,
            h,
            panes,
            events,
        };
        s.frames();
        s
    }

    fn frames(&mut self) {
        for _ in 0..3 {
            self.cx
                .update_window(self.h, |_, window, cx| window.render_frame(cx))
                .expect("frame");
            self.cx.run_until_parked();
        }
    }

    fn texts(&mut self, i: usize) -> Vec<String> {
        let pane = self.panes[i].clone();
        self.cx.update(|cx| {
            let p = pane.read(cx);
            let doc = p.runtime().doc();
            doc.preorder()
                .into_iter()
                .filter(|id| doc.nodes[id].tag == "Text")
                .filter_map(|id| p.shown(id).map(String::from))
                .collect()
        })
    }

    /// Load [`ASK`] into the first pane and press its button.
    fn ask(&mut self) {
        self.with_pane(0, |p, cx| {
            p.set_source(ASK, cx);
        });
        self.cx
            .update_window(self.h, |_, window, cx| {
                let target = window.find_all_by_label("Ask")[0].path().last().cloned();
                window.click(target.expect("id"), cx)
            })
            .expect("window");
        self.frames();
    }

    fn with_pane<R>(
        &mut self,
        i: usize,
        f: impl FnOnce(&mut ViewPane, &mut ui::Context<ViewPane>) -> R,
    ) -> R {
        let pane = self.panes[i].clone();
        let r = self.cx.update(|cx| pane.update(cx, f));
        self.frames();
        r
    }
}

struct Panes(Vec<Entity<ViewPane>>);

impl ui::Render for Panes {
    fn render(&mut self, _: &mut ui::Window, _: &mut ui::Context<Self>) -> impl ui::IntoElement {
        use ui::ParentElement;
        ui::div().children(self.0.iter().cloned())
    }
}

/// A view whose button asks the host for orders; the test presses it through the window, as
/// the reader does, so the pane runs the actions and the app hears them.
const ASK: &str = r#"<View version="0.1" local={{ rows: null }}>
  <Button onClick={query("orders", {}, local.rows); set(local.done, true)}>Ask</Button>
  <If when={request.orders.pending}><Text>Loading</Text></If>
  <Text>{len(local.rows)} rows</Text>
</View>"#;

fn a_request_answered_later_settles_through_the_pane_and_is_heard() {
    let mut s = Shown::with(Rc::new(FixtureHost::default().with_later("orders")), 1);
    s.ask();
    let waiting = s.with_pane(0, |p, _| p.waiting());
    assert_eq!(waiting.len(), 1, "{waiting:?}");
    assert_eq!(waiting[0].1, "query orders");
    assert!(s.texts(0).contains(&"Loading".to_string()));
    let rows = Value::list(vec![Value::Num(1.0), Value::Num(2.0)]);
    let ticket = waiting[0].0;
    s.with_pane(0, |p, cx| p.settle(ticket, Ok(rows), cx));
    assert!(s.with_pane(0, |p, _| p.waiting()).is_empty());
    assert!(
        s.texts(0).contains(&"2 rows".to_string()),
        "{:?}",
        s.texts(0)
    );
    assert_eq!(
        s.with_pane(0, |p, _| p.state("local.done")),
        Value::Bool(true)
    );
    let events = s.events.borrow().clone();
    assert!(
        matches!(
            events.first().map(Vec::as_slice),
            Some([Effect::Waiting { .. }])
        ),
        "the press is heard as a request taken for later: {events:?}"
    );
    assert!(
        events.last().is_some_and(|last| last.iter().any(
            |e| matches!(e, Effect::Host { request, ok: true, .. } if request == "query orders")
        ) && last
            .iter()
            .any(|e| matches!(e, Effect::Set { path, .. } if path == "local.done"))),
        "the answer and what waited for it are heard: {events:?}"
    );
}

fn state_written_from_outside_shows_and_shared_state_reaches_the_other_pane() {
    let mut s = Shown::with(Rc::new(FixtureHost::default()), 2);
    assert_eq!(s.texts(1)[0], "0 counted");
    let r = s.with_pane(0, |p, cx| p.set_state("shared.count", Value::Num(5.0), cx));
    assert_eq!(r, Ok(()));
    s.with_pane(1, |p, cx| p.shared_changed(cx));
    assert_eq!(s.texts(0)[0], "5 counted");
    assert_eq!(s.texts(1)[0], "5 counted");
    let refused = s.with_pane(0, |p, cx| p.set_state("data.count", Value::Num(1.0), cx));
    assert!(refused.is_err());
    s.with_pane(1, |p, cx| {
        p.set_state("local.rows", Value::list(vec![Value::Null]), cx)
    })
    .expect("local is writable");
    assert_eq!(s.texts(1)[1], "1 rows");
    assert_eq!(s.texts(0)[1], "0 rows", "local state is each pane's own");
}

fn a_denied_request_fails_and_the_view_reads_why() {
    let mut s = Shown::with(Rc::new(FixtureHost::default().with_later("orders")), 1);
    s.ask();
    let ticket = s.with_pane(0, |p, _| p.waiting())[0].0;
    s.with_pane(0, |p, cx| {
        p.settle(ticket, Err(HostError::Failed("offline".into())), cx)
    });
    let why = s
        .with_pane(0, |p, _| p.state("request.orders.error"))
        .to_text();
    assert!(why.contains("offline"), "{why}");
    assert_eq!(
        s.with_pane(0, |p, _| p.state("local.done")),
        Value::Null,
        "what waited on a failed request does not run"
    );
}

fn main() {
    let tests: &[(&str, fn())] = &[
        (
            "a_request_answered_later_settles_through_the_pane_and_is_heard",
            a_request_answered_later_settles_through_the_pane_and_is_heard,
        ),
        (
            "state_written_from_outside_shows_and_shared_state_reaches_the_other_pane",
            state_written_from_outside_shows_and_shared_state_reaches_the_other_pane,
        ),
        (
            "a_denied_request_fails_and_the_view_reads_why",
            a_denied_request_fails_and_the_view_reads_why,
        ),
    ];
    for (name, test) in tests {
        test();
        println!("test {name} ... ok");
    }
    println!("\ntest result: ok. {} passed; 0 failed", tests.len());
}
