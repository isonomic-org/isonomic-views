// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The driver behind `tests/e2e.rs`: the demo app in a headless window, the reader's
//! inputs (pointer, keys, wheel, window size), and a record of every step.
//!
//! With `HOST_DEMO_E2E_OUT=<dir>` each case writes `<dir>/<case>/` with one PNG per step
//! (`frame-000.png`, ...) and `steps.txt`, one line per step; `qa/e2e/run.sh` turns the
//! frames into a video. Without it nothing is written.

#![allow(dead_code)]

mod runner;

pub use runner::{Case, run};

use std::{cell::RefCell, fs, io::Write, path::PathBuf, rc::Rc, sync::Arc};

use ui::{
    AnyWindowHandle, AppContext, Bounds, Entity, HeadlessAppContext, Pixels, Point, ScrollDelta,
    WindowBounds, WindowOptions,
    assets::AllAssets,
    point, px, size,
    test::{ElementSnapshot, TestEventExt, TestQueryExt, TestWindowExt},
};
use views_gpui::{Appearance, Diagnostic, FrameClock, Value, ViewPane, appearance};
use views_host_demo::{DemoApp, Order, OrdersHost};

thread_local! {
    /// The step log of the case that is running, kept for the failure report.
    pub(crate) static STEPS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

/// A frame clock that never reads real time and never moves.
struct StoppedClock;

impl FrameClock for StoppedClock {
    fn start(&mut self) {}

    fn elapsed_us(&self) -> u64 {
        0
    }
}

/// The demo app in a headless window of a given size.
pub struct Demo {
    pub cx: HeadlessAppContext,
    pub h: AnyWindowHandle,
    pub app: Entity<DemoApp>,
    out: Option<PathBuf>,
    shots: usize,
}

/// `n` made-up orders, `C-00000` onwards.
pub fn orders(n: usize) -> Vec<Order> {
    (0..n)
        .map(|i| Order {
            id: format!("C-{i:05}"),
            customer: format!("Customer {i}"),
            total: (i % 97) as f64 * 10.0 + 5.0,
        })
        .collect()
}

impl Demo {
    /// The demo with its sample orders in a 720 by 640 window.
    pub fn open(case: &str) -> Demo {
        Demo::with(case, OrdersHost::sample(), 720., 640.)
    }

    /// The demo with `host` in a `w` by `h` window.
    pub fn with(case: &str, host: OrdersHost, w: f32, h: f32) -> Demo {
        let mut cx = HeadlessAppContext::with_platform(
            #[cfg(not(windows))]
            ui::platform::current_platform(true).text_system(),
            // The Windows headless platform uses a no-op text system.
            #[cfg(windows)]
            if std::env::var_os("HOST_DEMO_E2E_OUT").is_some() {
                Arc::new(ui::CosmicTextSystem::new("Segoe UI"))
            } else {
                ui::platform::current_platform(true).text_system()
            },
            Arc::new(AllAssets),
            #[cfg(not(windows))]
            ui::platform::current_headless_renderer,
            #[cfg(windows)]
            || {
                if std::env::var_os("HOST_DEMO_E2E_OUT").is_some() {
                    return Ok(Some(Box::new(ui::WgpuHeadlessRenderer::new()?)));
                }
                ui::platform::current_headless_renderer()
            },
        );
        cx.update(ui::init);
        let host = Rc::new(host);
        let (h, app) = cx
            .update(|cx| {
                cx.set_reduce_motion(true);
                ui::open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(Bounds {
                            origin: Default::default(),
                            size: size(px(w), px(h)),
                        })),
                        focus: true,
                        show: false,
                        ..Default::default()
                    },
                    cx,
                    |_, cx| {
                        let app = cx.new(|cx| DemoApp::new(host, cx));
                        // Every frame, the first included, is timed on a stopped clock, so a
                        // busy machine never cuts one; the count of elements still can.
                        let pane = app.read(cx).pane().clone();
                        pane.update(cx, |p, _| p.set_clock(Box::new(StoppedClock)));
                        app
                    },
                )
            })
            .expect("window");
        let out = std::env::var_os("HOST_DEMO_E2E_OUT").map(|d| PathBuf::from(d).join(case));
        if let Some(dir) = &out {
            let _ = fs::remove_dir_all(dir);
            fs::create_dir_all(dir).expect("output folder");
        }
        let mut d = Demo {
            cx,
            h,
            app,
            out,
            shots: 0,
        };
        d.frames();
        d.step("open");
        d
    }

    /// Draw until deferred work has landed.
    pub fn frames(&mut self) {
        for _ in 0..4 {
            self.cx
                .update_window(self.h, |_, window, cx| window.render_frame(cx))
                .expect("frame");
            self.cx.run_until_parked();
        }
    }

    /// Note a step and, when recording, save what the window shows now.
    pub fn step(&mut self, what: &str) {
        let line = format!(
            "{:03} {}",
            self.shots,
            what.replace(['\n', '\r', '\t'], " ")
        );
        STEPS.with(|s| s.borrow_mut().push(line.clone()));
        let Some(dir) = self.out.clone() else {
            self.shots += 1;
            return;
        };
        self.cx
            .capture_screenshot(self.h)
            .expect("capture step")
            .save(dir.join(format!("frame-{:03}.png", self.shots)))
            .expect("save frame");
        let mut log = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(dir.join("steps.txt"))
            .expect("steps file");
        writeln!(log, "{line}").expect("write step");
        self.shots += 1;
    }

    pub fn pane(&mut self) -> Entity<ViewPane> {
        let app = self.app.clone();
        self.cx.update(|cx| app.read(cx).pane().clone())
    }

    pub fn host(&mut self) -> Rc<OrdersHost> {
        let app = self.app.clone();
        self.cx.update(|cx| app.read(cx).host().clone())
    }

    /// A state value by dotted path, such as `data.orders`.
    pub fn state(&mut self, path: &str) -> Value {
        let pane = self.pane();
        self.cx.update(|cx| pane.read(cx).state(path))
    }

    pub fn open_orders(&mut self) -> usize {
        self.state("data.orders")
            .as_list()
            .map_or(0, <[Value]>::len)
    }

    pub fn approved(&mut self) -> Vec<String> {
        let host = self.host();
        host.approved()
    }

    pub fn log(&mut self) -> Vec<String> {
        let app = self.app.clone();
        self.cx.update(|cx| app.read(cx).log().to_vec())
    }

    pub fn diagnostics(&mut self) -> Vec<Diagnostic> {
        let pane = self.pane();
        self.cx.update(|cx| pane.read(cx).diagnostics())
    }

    pub fn truncated(&mut self) -> bool {
        let pane = self.pane();
        self.cx.update(|cx| pane.read(cx).truncated())
    }

    pub fn dark(&mut self) -> bool {
        self.cx.update(|cx| appearance(cx)) == Appearance::Dark
    }

    /// Every element the last frame registered, top to bottom.
    pub fn elements(&mut self) -> Vec<ElementSnapshot> {
        self.cx
            .update_window(self.h, |_, window, _| window.elements())
            .expect("window")
    }

    /// Every element with this accessible label.
    pub fn labelled(&mut self, label: &str) -> Vec<ElementSnapshot> {
        self.cx
            .update_window(self.h, |_, window, _| window.find_all_by_label(label))
            .expect("window")
    }

    /// The element that has keyboard focus, if the last frame registered one.
    pub fn focused(&mut self) -> Option<ElementSnapshot> {
        // A toast's close button registers no focus binding; asking it would panic.
        self.elements()
            .into_iter()
            .filter(|e| !format!("{:?}", e.path()).contains("Toast"))
            .find(|e| e.focused() == Some(true))
    }

    /// The window's content size.
    pub fn viewport(&mut self) -> (f32, f32) {
        let s = self
            .cx
            .update_window(self.h, |_, window, _| window.viewport_size())
            .expect("window");
        (f32::from(s.width), f32::from(s.height))
    }

    /// Press the `nth` element labelled `label` with the pointer.
    pub fn press_label(&mut self, label: &str, nth: usize) {
        let all = self.labelled(label);
        let target = all
            .get(nth)
            .and_then(|e| e.path().last().cloned())
            .unwrap_or_else(|| panic!("no {label:?} number {nth}; {} on screen", all.len()));
        self.cx
            .update_window(self.h, |_, window, cx| window.click(target, cx))
            .expect("window");
        self.frames();
        self.step(&format!("click {label:?} #{nth}"));
    }

    /// Press one of the app's own toolbar buttons.
    pub fn press(&mut self, id: &'static str) {
        self.cx
            .update_window(self.h, |_, window, cx| window.click(id, cx))
            .expect("window");
        self.frames();
        self.step(&format!("click {id}"));
    }

    /// Press at a window point, without looking for an element there.
    pub fn click_at(&mut self, at: Point<Pixels>) {
        self.cx
            .update_window(self.h, |_, window, cx| {
                window.pointer_move(at, None, cx);
                window.pointer_down(at, ui::MouseButton::Left, cx);
                window.pointer_up(at, ui::MouseButton::Left, cx);
            })
            .expect("window");
        self.frames();
        self.step(&format!(
            "click at {:?}",
            (f32::from(at.x), f32::from(at.y))
        ));
    }

    /// Move the pointer over a window point.
    pub fn hover_at(&mut self, at: Point<Pixels>) {
        self.cx
            .update_window(self.h, |_, window, cx| window.pointer_move(at, None, cx))
            .expect("window");
        self.frames();
        self.step(&format!("hover {:?}", (f32::from(at.x), f32::from(at.y))));
    }

    /// A key press (`tab`, `shift-tab`, `enter`, `space`, ...) to whatever has focus.
    pub fn key(&mut self, key: &str) {
        let k = key.to_string();
        self.cx
            .update_window(self.h, move |_, window, cx| window.press(&k, cx))
            .expect("window");
        self.frames();
        self.step(&format!("key {key}"));
    }

    /// Move the keyboard focus to the next control, as the platform's focus order has it.
    pub fn focus_next(&mut self) {
        self.cx
            .update_window(self.h, |_, window, cx| window.focus_next(cx))
            .expect("window");
        self.frames();
        self.step("focus next");
    }

    /// A pointer drag between two window points, as a text selection is made.
    pub fn drag(&mut self, from: Point<Pixels>, to: Point<Pixels>) {
        self.cx
            .update_window(self.h, move |_, window, cx| window.drag(from, to, cx))
            .expect("window");
        self.frames();
        self.step("drag");
    }

    /// What the app's clipboard holds as text.
    pub fn clipboard(&mut self) -> Option<String> {
        self.cx
            .update(|cx| cx.read_from_clipboard())
            .and_then(|c| c.text())
    }

    /// A wheel turn of `dy` pixels at a window point (negative shows what is below).
    pub fn wheel_at(&mut self, at: Point<Pixels>, dy: f32) {
        self.cx
            .update_window(self.h, move |_, window, cx| {
                window.pointer_move(at, None, cx);
                let e = ui::ScrollEvent {
                    position: at,
                    delta: ScrollDelta::Pixels(point(px(0.), px(dy))),
                    ..Default::default()
                };
                window.dispatch_event(ui::PlatformInput::Scroll(e), cx);
            })
            .expect("window");
        self.frames();
        self.step(&format!(
            "wheel {dy} at {:?}",
            (f32::from(at.x), f32::from(at.y))
        ));
    }

    /// Give the window a new content size.
    pub fn resize(&mut self, w: f32, h: f32) {
        self.cx
            .update_window(self.h, move |_, window, cx| {
                window.resize(size(px(w), px(h)));
                window.bounds_changed(cx);
            })
            .expect("window");
        self.frames();
        self.step(&format!("resize {w}x{h}"));
    }
}

/// The middle of an element's bounds.
pub fn centre(e: &ElementSnapshot) -> Point<Pixels> {
    let b = e.bounds();
    point(
        b.origin.x + b.size.width / 2.,
        b.origin.y + b.size.height / 2.,
    )
}

/// Whether an element lies wholly inside a `w` by `h` window.
pub fn inside(e: &ElementSnapshot, w: f32, h: f32) -> bool {
    let b = e.bounds();
    let (x, y) = (f32::from(b.origin.x), f32::from(b.origin.y));
    let (bw, bh) = (f32::from(b.size.width), f32::from(b.size.height));
    x >= -0.5 && y >= -0.5 && x + bw <= w + 0.5 && y + bh <= h + 0.5
}
