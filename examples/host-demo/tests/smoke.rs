// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Runs the demo app headless, as CI does: the view loads with the app's data, a press on
//! "Approve" reaches the app's host and comes back as an event, an order the app adds shows
//! up, an edit to the source keeps the view's state, and the theme switches. With
//! `HOST_DEMO_SHOT=<path>` it also writes a PNG of each theme.
//!
//! The UI platform must be created on the main thread (macOS insists), so this file has its
//! own `main` instead of the standard harness.

use std::{rc::Rc, sync::Arc};

use ui::{
    AnyWindowHandle, AppContext, Bounds, Entity, HeadlessAppContext, WindowBounds, WindowOptions,
    assets::AllAssets,
    px, size,
    test::{TestQueryExt, TestWindowExt},
};
use views_gpui::{Appearance, Edit, Severity, Value, ViewPane, appearance};
use views_host_demo::{DemoApp, OrdersHost};

struct Demo {
    cx: HeadlessAppContext,
    h: AnyWindowHandle,
    app: Entity<DemoApp>,
}

impl Demo {
    fn open() -> Demo {
        let mut cx = HeadlessAppContext::with_platform(
            ui::platform::current_platform(true).text_system(),
            Arc::new(AllAssets),
            ui::platform::current_headless_renderer,
        );
        cx.update(ui::init);
        let host = Rc::new(OrdersHost::sample());
        let (h, app) = cx
            .update(|cx| {
                cx.set_reduce_motion(true);
                ui::open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(Bounds {
                            origin: Default::default(),
                            size: size(px(720.), px(640.)),
                        })),
                        focus: false,
                        show: false,
                        ..Default::default()
                    },
                    cx,
                    |_, cx| cx.new(|cx| DemoApp::new(host, cx)),
                )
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

    fn state(&mut self, path: &str) -> Value {
        let pane = self.pane();
        self.cx.update(|cx| pane.read(cx).state(path))
    }

    fn open_orders(&mut self) -> usize {
        self.state("data.orders")
            .as_list()
            .map_or(0, <[Value]>::len)
    }

    /// Press the first element whose accessible label is `label`, as the reader does.
    fn press_label(&mut self, label: &str) {
        let target = self
            .cx
            .update_window(self.h, |_, window, _| {
                window
                    .find_all_by_label(label)
                    .first()
                    .and_then(|e| e.path().last().cloned())
            })
            .expect("window")
            .unwrap_or_else(|| panic!("nothing labelled {label:?} on screen"));
        self.cx
            .update_window(self.h, |_, window, cx| window.click(target, cx))
            .expect("window");
        self.frames();
    }

    /// Press one of the app's own toolbar buttons.
    fn press(&mut self, id: &'static str) {
        self.cx
            .update_window(self.h, |_, window, cx| window.click(id, cx))
            .expect("window");
        self.frames();
    }

    fn shot(&mut self, name: &str) {
        let image = self.cx.capture_screenshot(self.h).expect("screenshot");
        assert!(image.width() > 0 && image.height() > 0);
        if let Ok(dir) = std::env::var("HOST_DEMO_SHOT") {
            image
                .save(format!("{dir}/host-demo-{name}.png"))
                .expect("save");
        }
    }
}

fn the_view_loads_with_the_apps_data_and_no_errors() {
    let mut d = Demo::open();
    assert_eq!(d.open_orders(), 3);
    let pane = d.pane();
    let diags = d.cx.update(|cx| pane.read(cx).diagnostics());
    assert!(
        diags.iter().all(|x| x.severity != Severity::Error),
        "{diags:?}"
    );
    let heading = d.cx.update(|cx| {
        let p = pane.read(cx);
        p.find("Heading")
            .and_then(|id| p.shown(id))
            .map(String::from)
    });
    assert_eq!(heading.as_deref(), Some("Open orders"));
    d.shot("light");
}

fn approving_reaches_the_host_and_the_app_reloads_the_data() {
    let mut d = Demo::open();
    d.press_label("Approve");
    let app = d.app.clone();
    let (approved, log) = d.cx.update(|cx| {
        let a = app.read(cx);
        (a.host().approved(), a.log().to_vec())
    });
    assert_eq!(approved, vec!["A-1001".to_string()]);
    assert_eq!(log, vec!["call approve: done".to_string()]);
    assert_eq!(d.open_orders(), 2, "the app reloaded the view's data");
    assert_eq!(
        d.state("shared.approved"),
        Value::list(vec![Value::str("A-1001")])
    );
    assert_eq!(d.state("local.last"), Value::str("A-1001"));
    assert_eq!(d.state("request.approve.pending"), Value::Bool(false));
}

fn an_order_the_app_adds_shows_up_and_state_survives_an_edit() {
    let mut d = Demo::open();
    d.press_label("Approve");
    d.press("new-order");
    assert_eq!(d.open_orders(), 3);
    let pane = d.pane();
    let edited = d.cx.update(|cx| {
        pane.update(cx, |p, cx| {
            p.apply_edits(&[Edit::new("Open orders", "Waiting orders")], cx)
        })
    });
    assert!(edited.is_ok(), "{edited:?}");
    d.frames();
    let bad = d.cx.update(|cx| {
        pane.update(cx, |p, cx| {
            p.apply_edits(&[Edit::new("no such text", "x")], cx)
        })
    });
    let err = bad.expect_err("an edit that finds nothing is refused");
    assert!(err.to_string().contains("found nothing"), "{err}");
    assert_eq!(d.state("local.last"), Value::str("A-1001"));
    assert_eq!(
        d.state("shared.approved").as_list().map(<[Value]>::len),
        Some(1)
    );
}

fn the_theme_switches_and_back() {
    let mut d = Demo::open();
    assert_eq!(d.cx.update(|cx| appearance(cx)), Appearance::Light);
    d.press("theme");
    assert_eq!(d.cx.update(|cx| appearance(cx)), Appearance::Dark);
    assert_eq!(d.open_orders(), 3, "switching the theme keeps the view");
    d.shot("dark");
    d.press("theme");
    assert_eq!(d.cx.update(|cx| appearance(cx)), Appearance::Light);
}

fn main() {
    let tests: &[(&str, fn())] = &[
        (
            "the_view_loads_with_the_apps_data_and_no_errors",
            the_view_loads_with_the_apps_data_and_no_errors,
        ),
        (
            "approving_reaches_the_host_and_the_app_reloads_the_data",
            approving_reaches_the_host_and_the_app_reloads_the_data,
        ),
        (
            "an_order_the_app_adds_shows_up_and_state_survives_an_edit",
            an_order_the_app_adds_shows_up_and_state_survives_an_edit,
        ),
        ("the_theme_switches_and_back", the_theme_switches_and_back),
    ];
    for (name, test) in tests {
        test();
        println!("test {name} ... ok");
    }
    println!("\ntest result: ok. {} passed; 0 failed", tests.len());
}
