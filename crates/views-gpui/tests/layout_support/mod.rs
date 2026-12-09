// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Shared helpers for the layout tests: a headless window around a view pane,
//! lookups by tag, and a runner that runs every case on the main thread and reports each.

#![allow(dead_code)]

use std::{
    panic::{self, AssertUnwindSafe},
    sync::{Arc, Mutex},
};

use ui::{
    AnyWindowHandle, App, AppContext, Bounds, ElementId, Entity, HeadlessAppContext, Modifiers,
    MouseButton, MouseDownEvent, MouseUpEvent, Pixels, PlatformInput, Point, ScrollDelta, Window,
    WindowBounds, WindowOptions,
    assets::AllAssets,
    point, px, size,
    test::{ElementSnapshot, TestWindowExt},
};
use views_expr::Value;
use views_gpui::ViewPane;
use views_ir::{Edit, NodeId};
use views_runtime::Frame;

/// A view pane in a headless window of a given size.
pub struct Shown {
    pub cx: HeadlessAppContext,
    pub h: AnyWindowHandle,
    pub pane: Entity<ViewPane>,
}

impl Shown {
    /// Open `src` in a window `w` by `h` logical pixels.
    pub fn open(src: &str, w: f32, h: f32) -> Self {
        let src = src.to_string();
        Self::with(move || ViewPane::new(&src), w, h)
    }

    /// Open the pane `make` builds in a window `w` by `h` logical pixels.
    pub fn with(make: impl FnOnce() -> ViewPane + 'static, w: f32, h: f32) -> Self {
        let mut cx = HeadlessAppContext::with_platform(
            ui::platform::current_platform(true).text_system(),
            Arc::new(AllAssets),
            ui::platform::current_headless_renderer,
        );
        cx.update(ui::init);
        let (h, pane) = cx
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
                    |_, cx| cx.new(|_| make()),
                )
            })
            .expect("window");
        let mut s = Self { cx, h, pane };
        s.frames();
        s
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

    /// Act on the window, then draw.
    pub fn window(&mut self, act: impl FnOnce(&mut Window, &mut App)) {
        self.cx
            .update_window(self.h, |_, window, cx| act(window, cx))
            .expect("window");
        self.frames();
    }

    /// Every node with this tag, in document order.
    pub fn nodes(&mut self, tag: &str) -> Vec<NodeId> {
        let pane = self.pane.clone();
        self.cx.update(|cx| {
            let doc = pane.read(cx).runtime().doc();
            doc.preorder()
                .into_iter()
                .filter(|id| doc.nodes[id].tag == tag)
                .collect()
        })
    }

    pub fn node(&mut self, tag: &str, nth: usize) -> NodeId {
        let all = self.nodes(tag);
        *all.get(nth)
            .unwrap_or_else(|| panic!("no {tag} number {nth}; found {}", all.len()))
    }

    /// The element ID of one instance of a node.
    pub fn eid_of(&mut self, id: NodeId, frame: &Frame) -> ElementId {
        let pane = self.pane.clone();
        self.cx.update(|cx| pane.read(cx).opener_id(id, frame))
    }

    /// The element ID of the `nth` node with this tag, outside any loop.
    pub fn eid(&mut self, tag: &str, nth: usize) -> ElementId {
        let id = self.node(tag, nth);
        self.eid_of(id, &Frame::root())
    }

    /// The loop frames of the `nth` `For`.
    pub fn loop_frames(&mut self, nth: usize) -> Vec<Frame> {
        let id = self.node("For", nth);
        let pane = self.pane.clone();
        self.cx
            .update(|cx| pane.read(cx).runtime().for_frames(id, &Frame::root()))
    }

    /// What the last frame registered for an element, if it was drawn.
    pub fn snap(&mut self, id: ElementId) -> Option<ElementSnapshot> {
        self.cx
            .update_window(self.h, |_, window, _| window.try_find(id))
            .expect("window")
    }

    /// A part of an element, found inside it.
    pub fn part(&mut self, scope: ElementId, part: ElementId) -> Option<ElementSnapshot> {
        self.cx
            .update_window(self.h, |_, window, _| window.within(scope).try_find(part))
            .expect("window")
    }

    /// The bounds of the `nth` `Text` (or any tag that registers itself) outside loops.
    pub fn bounds(&mut self, tag: &str, nth: usize) -> Bounds<Pixels> {
        let id = self.eid(tag, nth);
        self.snap(id.clone())
            .unwrap_or_else(|| panic!("{tag} {nth} ({id:?}) was not drawn"))
            .bounds()
    }

    /// Whether the `nth` node with this tag was drawn inside the window and its clip.
    pub fn visible(&mut self, tag: &str, nth: usize) -> bool {
        let id = self.eid(tag, nth);
        self.snap(id).is_some_and(|s| s.visible())
    }

    /// The text the `nth` node with this tag showed in the last frame.
    pub fn shown(&mut self, tag: &str, nth: usize) -> Option<String> {
        let id = self.node(tag, nth);
        let pane = self.pane.clone();
        self.cx
            .update(|cx| pane.read(cx).shown(id).map(str::to_string))
    }

    /// The codes of the pane's diagnostics.
    pub fn codes(&mut self) -> Vec<String> {
        let pane = self.pane.clone();
        self.cx.update(|cx| {
            pane.read(cx)
                .diagnostics()
                .into_iter()
                .map(|d| d.code)
                .collect()
        })
    }

    /// A state value by path, such as `["local", "open"]`.
    pub fn get(&mut self, path: &[&str]) -> Value {
        let path: Vec<String> = path.iter().map(|s| s.to_string()).collect();
        let pane = self.pane.clone();
        self.cx.update(|cx| pane.read(cx).runtime().get(&path))
    }

    /// Run the `prop` event of the `nth` node with this tag, as a press would.
    pub fn fire(&mut self, tag: &str, nth: usize, prop: &str) {
        let id = self.node(tag, nth);
        let pane = self.pane.clone();
        self.cx.update(|cx| {
            pane.update(cx, |p, cx| {
                p.runtime().dispatch(id, prop, &Frame::root(), Value::Null);
                cx.notify();
            })
        });
        self.frames();
    }

    /// Click a part of an element.
    pub fn click_part(&mut self, scope: ElementId, part: ElementId) {
        self.window(|w, cx| w.within(scope).click(part, cx));
    }

    /// Click an element.
    pub fn click(&mut self, id: ElementId) {
        self.window(|w, cx| w.click(id, cx));
    }

    /// Send a key to the focus.
    pub fn press(&mut self, key: &str) {
        let key = key.to_string();
        self.window(move |w, cx| w.press(&key, cx));
    }

    /// A wheel turn of `dx`, `dy` pixels over an element (negative `dy` moves the content
    /// up, showing what is below).
    pub fn wheel(&mut self, over: ElementId, dx: f32, dy: f32) {
        self.window(move |w, cx| w.scroll(over, ScrollDelta::Pixels(point(px(dx), px(dy))), cx));
    }

    /// A pointer drag between two window points.
    pub fn drag(&mut self, from: Point<Pixels>, to: Point<Pixels>) {
        self.window(move |w, cx| w.drag(from, to, cx));
    }

    /// Two presses at a window point, the second counted as a double click.
    pub fn double_click_at(&mut self, at: Point<Pixels>) {
        for count in 1..=2 {
            let down = PlatformInput::MouseDown(MouseDownEvent {
                button: MouseButton::Left,
                position: at,
                modifiers: Modifiers::default(),
                click_count: count,
                first_mouse: false,
            });
            let up = PlatformInput::MouseUp(MouseUpEvent {
                button: MouseButton::Left,
                position: at,
                modifiers: Modifiers::default(),
                click_count: count,
            });
            self.window(move |w, cx| {
                w.dispatch_event(down, cx);
                w.dispatch_event(up, cx);
            });
        }
    }

    /// Give the window a new content size.
    pub fn resize(&mut self, w: f32, h: f32) {
        self.window(move |win, cx| {
            win.resize(size(px(w), px(h)));
            win.bounds_changed(cx);
        });
    }

    /// Stream a chunk of source into the pane.
    pub fn append(&mut self, chunk: &str) {
        let pane = self.pane.clone();
        self.cx.update(|cx| {
            pane.update(cx, |p, cx| {
                p.append(chunk, cx);
            })
        });
        self.frames();
    }

    /// Apply one find-and-replace edit to the source.
    pub fn edit(&mut self, find: &str, replace: &str) {
        let pane = self.pane.clone();
        let e = Edit {
            find: find.into(),
            replace: replace.into(),
        };
        self.cx.update(|cx| {
            pane.update(cx, |p, cx| {
                p.apply_edits(&[e], cx).expect("edit applies");
            })
        });
        self.frames();
    }
}

/// The diagnostic codes `views_catalog::check` gives a source.
pub fn check_codes(src: &str) -> Vec<String> {
    views_catalog::check(src)
        .diagnostics
        .into_iter()
        .map(|d| d.code)
        .collect()
}

/// Logical pixels as a plain number.
pub fn f(p: Pixels) -> f32 {
    f32::from(p)
}

/// Whether two lengths agree to within a pixel.
pub fn near(a: Pixels, b: Pixels) -> bool {
    (f(a) - f(b)).abs() <= 1.0
}

/// A small deterministic generator for loops over made-up inputs.
pub struct Gen(u64);

impl Gen {
    pub fn new(seed: u64) -> Self {
        Gen(seed.max(1))
    }

    pub fn next(&mut self) -> u64 {
        // xorshift64
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    pub fn below(&mut self, n: u64) -> u64 {
        self.next() % n.max(1)
    }
}

static LAST_PANIC: Mutex<String> = Mutex::new(String::new());

/// Run every case on this thread, one line per case, and exit non-zero if any failed. The
/// first non-flag argument filters cases by name, like the standard harness.
pub fn run(file: &str, cases: &[(&str, fn())]) {
    let filter = std::env::args().skip(1).find(|a| !a.starts_with('-'));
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
            format!("{}{at}", msg.replace('\n', " "));
    }));
    let (mut ran, mut failed) = (0, 0);
    for (name, case) in cases {
        if filter.as_deref().is_some_and(|f| !name.contains(f)) {
            continue;
        }
        ran += 1;
        match panic::catch_unwind(AssertUnwindSafe(case)) {
            Ok(()) => println!("case {name} ... ok"),
            Err(_) => {
                failed += 1;
                let msg = LAST_PANIC.lock().unwrap_or_else(|e| e.into_inner()).clone();
                println!("case {name} ... FAILED: {msg}");
            }
        }
    }
    println!("\n{file}: {} passed; {failed} failed", ran - failed);
    if failed > 0 {
        std::process::exit(1);
    }
}
