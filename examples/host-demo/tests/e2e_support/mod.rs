// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The driver behind `tests/e2e.rs`: the demo app in a headless window, the reader's
//! inputs (pointer, keys, wheel, window size), and a record of every step.
//!
//! With `HOST_DEMO_E2E_OUT=<dir>` each case writes `<dir>/<case>/` with one PNG per step
//! (`frame-000.png`, ...) and `steps.txt`, one line per step; `qa/e2e/run.sh` turns the
//! frames into a video. Without it nothing is written.

#![allow(dead_code)]

use std::{
    cell::RefCell,
    fs,
    io::Write,
    panic::{self, AssertUnwindSafe},
    path::PathBuf,
    rc::Rc,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use ui::{
    AnyWindowHandle, AppContext, Bounds, Entity, HeadlessAppContext, Pixels, Point, ScrollDelta,
    WindowBounds, WindowOptions,
    assets::AllAssets,
    point, px, size,
    test::{ElementSnapshot, TestEventExt, TestQueryExt, TestWindowExt},
};
use views_gpui::{Appearance, Diagnostic, Value, ViewPane, appearance};
use views_host_demo::{DemoApp, Order, OrdersHost};

thread_local! {
    /// The step log of the case that is running, kept for the failure report.
    static STEPS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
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
            ui::platform::current_platform(true).text_system(),
            Arc::new(AllAssets),
            ui::platform::current_headless_renderer,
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
                    |_, cx| cx.new(|cx| DemoApp::new(host, cx)),
                )
            })
            .expect("window");
        let out = std::env::var_os("HOST_DEMO_E2E_OUT").map(|d| PathBuf::from(d).join(case));
        if let Some(dir) = &out {
            let _ = fs::remove_dir_all(dir);
            fs::create_dir_all(dir).expect("output folder");
        }
        STEPS.with(|s| s.borrow_mut().clear());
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
        let line = format!("{:03} {what}", self.shots);
        STEPS.with(|s| s.borrow_mut().push(line.clone()));
        let Some(dir) = self.out.clone() else {
            self.shots += 1;
            return;
        };
        // Where no headless renderer starts (some Windows machines) the steps are still
        // written, without pictures.
        match self.cx.capture_screenshot(self.h) {
            Ok(image) => image
                .save(dir.join(format!("frame-{:03}.png", self.shots)))
                .expect("save frame"),
            Err(e) if self.shots == 0 => eprintln!("no screenshots on this machine: {e}"),
            Err(_) => {}
        }
        let mut log = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(dir.join("steps.txt"))
            .expect("steps file");
        let _ = writeln!(log, "{line}");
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

    /// Time one closure on this demo.
    pub fn timed(&mut self, act: impl FnOnce(&mut Demo)) -> Duration {
        let t = Instant::now();
        act(self);
        t.elapsed()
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

/// One case: its name, the test, and the issue that tracks it when it is known to fail.
pub struct Case {
    pub name: &'static str,
    pub run: fn(),
    pub known: Option<&'static str>,
}

static LAST_PANIC: Mutex<String> = Mutex::new(String::new());

/// Run every case on this thread, one line per case. A case with a known issue is skipped
/// unless `--include-ignored` is given; then its result is reported but does not fail the
/// run. With `HOST_DEMO_E2E_OUT` the results also go to `<dir>/results.tsv`. The first
/// argument that is not a flag filters cases by name.
pub fn run(cases: &[Case]) {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let filter = args.iter().find(|a| !a.starts_with('-')).cloned();
    let all = args
        .iter()
        .any(|a| a == "--include-ignored" || a == "--ignored");
    panic::set_hook(Box::new(|info| {
        let msg = if let Some(s) = info.payload().downcast_ref::<&str>() {
            s.to_string()
        } else if let Some(s) = info.payload().downcast_ref::<String>() {
            s.clone()
        } else {
            "panic".to_string()
        };
        let at = info
            .location()
            .map(|l| format!(" ({}:{})", l.file(), l.line()))
            .unwrap_or_default();
        *LAST_PANIC.lock().unwrap_or_else(|e| e.into_inner()) =
            format!("{}{at}", msg.replace(['\n', '\t'], " "));
    }));
    let out = std::env::var_os("HOST_DEMO_E2E_OUT").map(PathBuf::from);
    let mut rows = Vec::new();
    let (mut passed, mut failed, mut skipped, mut known_failed) = (0, 0, 0, 0);
    for case in cases {
        if filter.as_deref().is_some_and(|f| !case.name.contains(f)) {
            continue;
        }
        if case.known.is_some() && !all {
            skipped += 1;
            println!(
                "case {} ... ignored ({})",
                case.name,
                case.known.unwrap_or("")
            );
            rows.push(format!(
                "{}\tignored\t{}\t",
                case.name,
                case.known.unwrap_or("")
            ));
            continue;
        }
        let t = Instant::now();
        let result = panic::catch_unwind(AssertUnwindSafe(case.run));
        let ms = t.elapsed().as_millis();
        let known = case.known.unwrap_or("");
        match result {
            Ok(()) => {
                passed += 1;
                println!("case {} ... ok ({ms} ms)", case.name);
                rows.push(format!("{}\tok\t{known}\t{ms} ms", case.name));
            }
            Err(_) => {
                let msg = LAST_PANIC.lock().unwrap_or_else(|e| e.into_inner()).clone();
                let last = STEPS.with(|s| s.borrow().last().cloned().unwrap_or_default());
                if case.known.is_some() {
                    known_failed += 1;
                    println!("case {} ... FAILED as known ({known}): {msg}", case.name);
                    rows.push(format!(
                        "{}\tknown\t{known}\t{msg} (after step {last})",
                        case.name
                    ));
                } else {
                    failed += 1;
                    println!("case {} ... FAILED after step {last}: {msg}", case.name);
                    rows.push(format!(
                        "{}\tFAILED\t\t{msg} (after step {last})",
                        case.name
                    ));
                }
            }
        }
    }
    println!(
        "\ne2e: {passed} passed; {failed} failed; {known_failed} failed as known; {skipped} ignored"
    );
    if let Some(dir) = out {
        let _ = fs::create_dir_all(&dir);
        let body = format!("case\tresult\tissue\tnote\n{}\n", rows.join("\n"));
        let _ = fs::write(dir.join("results.tsv"), body);
    }
    if failed > 0 {
        std::process::exit(1);
    }
}
