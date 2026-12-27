// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! A hidden window that shows a `ViewPane` for the form control tests: frames, state reads
//! and writes, the nodes and what they showed, and (in `input.rs`) presses, keys and typing.
//! Every helper draws the frames it needs, so a read after an action sees its result. The UI
//! platform must be created on the main thread, so each test file has its own `main`.

// A test file uses only part of the helpers; the rest must not fail clippy.
#![allow(dead_code, unused_imports)]

mod input;

use std::{rc::Rc, sync::Arc};

/// The window test traits, so that `window.click`, `window.press` and `find_all_by_role`
/// work in a test file that uses this module.
pub use ui::test::{ElementSnapshot, TestQueryExt, TestWindowExt};
use ui::{
    AnyWindowHandle, AppContext, Bounds, ElementId, Entity, HeadlessAppContext, WindowBounds,
    WindowOptions, assets::AllAssets, px, size,
};
pub use views_expr::Value;
pub use views_gpui::{FrameClock, ViewPane};
pub use views_ir::{Diagnostic, Edit, Limits, NodeId};
pub use views_runtime::{FixtureHost, Frame, Host, MemoryStore, SharedHandle};

/// A frame clock that never moves: no frame is cut by real time.
struct Stopped;

impl FrameClock for Stopped {
    fn start(&mut self) {}

    fn elapsed_us(&self) -> u64 {
        0
    }
}

/// The window size the tests draw in, unless [`Shown::open`] is given another height.
pub const WIDTH: f32 = 720.;
pub const HEIGHT: f32 = 900.;

/// Frames drawn after each action: enough for focus, deferred updates and overlays to settle.
pub const SETTLE: usize = 4;

/// A headless window showing one `ViewPane`, with reduced motion on.
pub struct Shown {
    pub cx: HeadlessAppContext,
    pub h: AnyWindowHandle,
    pub pane: Entity<ViewPane>,
    /// The fixture host, when the window was opened with one (to read links opened, etc.).
    pub host: Option<Rc<FixtureHost>>,
}

/// What a field showed around its control in the last frame (a copy of `ViewPane::field`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Note {
    pub required: bool,
    pub error: Option<String>,
    pub description: Option<String>,
}

impl Shown {
    /// The view `src` with the default fixture host, a memory store and default limits.
    pub fn of(src: impl AsRef<str>) -> Self {
        Self::with(src, FixtureHost::default())
    }

    /// The view `src` with this fixture host (for time, results, slots, granted requests).
    pub fn with(src: impl AsRef<str>, host: FixtureHost) -> Self {
        let host = Rc::new(host);
        let mut s = Self::open(src, host.clone(), Limits::default(), HEIGHT);
        s.host = Some(host);
        s
    }

    /// The view `src` with the default fixture host and these limits.
    pub fn with_limits(src: impl AsRef<str>, limits: Limits) -> Self {
        let host = Rc::new(FixtureHost::default());
        let mut s = Self::open(src, host.clone(), limits, HEIGHT);
        s.host = Some(host);
        s
    }

    /// The general opener: any host, any limits, a window `height` pixels tall.
    pub fn open(src: impl AsRef<str>, host: Rc<dyn Host>, limits: Limits, height: f32) -> Self {
        Self::open_in(src, host, MemoryStore::handle(), limits, height)
    }

    /// As `open`, with shared state in `store`, which a test may fill beforehand.
    pub fn open_in(
        src: impl AsRef<str>,
        host: Rc<dyn Host>,
        store: SharedHandle,
        limits: Limits,
        height: f32,
    ) -> Self {
        let src = src.as_ref().to_string();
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
                            size: size(px(WIDTH), px(height)),
                        })),
                        focus: false,
                        show: false,
                        ..Default::default()
                    },
                    cx,
                    |_, cx| {
                        cx.new(|_| {
                            let mut p = ViewPane::with_host(&src, host, store, limits);
                            p.set_clock(Box::new(Stopped));
                            p
                        })
                    },
                )
            })
            .expect("window");
        let mut s = Self {
            cx,
            h,
            pane,
            host: None,
        };
        s.frames();
        s
    }

    // ----- frames and access -----

    /// Draw one frame, without waiting for deferred work.
    pub fn frame(&mut self) {
        self.cx
            .update_window(self.h, |_, window, cx| window.render_frame(cx))
            .expect("frame");
    }

    /// Draw [`SETTLE`] frames, running deferred work after each.
    pub fn frames(&mut self) {
        for _ in 0..SETTLE {
            self.frame();
            self.cx.run_until_parked();
        }
    }

    /// Run `act` on the window, then draw the frames; returns what `act` returns.
    pub fn window<R>(&mut self, act: impl FnOnce(&mut ui::Window, &mut ui::App) -> R) -> R {
        let r = self
            .cx
            .update_window(self.h, |_, window, cx| act(window, cx))
            .expect("window");
        self.frames();
        r
    }

    /// Read the pane (no frames drawn).
    pub fn read<R>(&mut self, f: impl FnOnce(&ViewPane, &ui::App) -> R) -> R {
        let pane = self.pane.clone();
        self.cx.update(|cx| f(pane.read(cx), cx))
    }

    /// Change the pane, notify it, then draw the frames.
    pub fn update<R>(
        &mut self,
        f: impl FnOnce(&mut ViewPane, &mut ui::Context<ViewPane>) -> R,
    ) -> R {
        let pane = self.pane.clone();
        let r = self.cx.update(|cx| {
            pane.update(cx, |p, cx| {
                let r = f(p, cx);
                cx.notify();
                r
            })
        });
        self.frames();
        r
    }

    /// True on macOS, where the secondary modifier is `cmd`.
    pub fn is_mac(&mut self) -> bool {
        self.cx.update(|cx| cx.platform_info().is_mac())
    }

    /// `key` with the platform's secondary modifier: `secondary("enter")` is "cmd-enter" on
    /// macOS and "ctrl-enter" elsewhere.
    pub fn secondary(&mut self, key: &str) -> String {
        let m = if self.is_mac() { "cmd" } else { "ctrl" };
        format!("{m}-{key}")
    }

    // ----- state -----

    /// `local.<field>`.
    pub fn local(&mut self, field: &str) -> Value {
        self.get(&format!("local.{field}"))
    }

    /// A value by dotted path, for example "shared.seats" or "local.rows.0.name".
    pub fn get(&mut self, path: &str) -> Value {
        let path = split(path);
        self.read(|p, _| p.runtime().get(&path))
    }

    /// Set a value by dotted path, as an action of the view does, then draw the frames.
    pub fn set(&mut self, path: &str, v: Value) {
        let path = split(path);
        self.update(|p, _| p.runtime().set(&path, v).expect("set"));
    }

    // ----- nodes and what was drawn -----

    /// Every node with this tag, in document order.
    pub fn nodes(&mut self, tag: &str) -> Vec<NodeId> {
        self.read(|p, _| {
            let doc = p.runtime().doc();
            doc.preorder()
                .into_iter()
                .filter(|id| doc.nodes[id].tag == tag)
                .collect()
        })
    }

    /// The `nth` node with this tag, if there is one.
    pub fn try_node(&mut self, tag: &str, nth: usize) -> Option<NodeId> {
        self.nodes(tag).get(nth).copied()
    }

    /// The `nth` node with this tag; panics if there is none.
    #[track_caller]
    pub fn node(&mut self, tag: &str, nth: usize) -> NodeId {
        self.try_node(tag, nth)
            .unwrap_or_else(|| panic!("no {tag} number {nth} in the view"))
    }

    /// The element ID the node's control draws with (first instance, outside any loop).
    pub fn eid_of(&mut self, id: NodeId) -> ElementId {
        self.read(|p, _| p.opener_id(id, &Frame::root()))
    }

    /// The element ID of the `nth` `tag` control.
    pub fn eid(&mut self, tag: &str, nth: usize) -> ElementId {
        let id = self.node(tag, nth);
        self.eid_of(id)
    }

    /// The text the `nth` `tag` node showed in the last frame ("" when it showed none).
    pub fn shown(&mut self, tag: &str, nth: usize) -> String {
        let id = self.node(tag, nth);
        self.read(|p, _| p.shown(id).unwrap_or_default().to_string())
    }

    /// True when the `nth` `tag` node was drawn in the last frame.
    pub fn is_drawn(&mut self, tag: &str, nth: usize) -> bool {
        let id = self.node(tag, nth);
        self.read(|p, _| p.shown(id).is_some())
    }

    /// The field note (`ViewPane::field`) of the `nth` `tag` node, if it drew one.
    pub fn note(&mut self, tag: &str, nth: usize) -> Option<Note> {
        let id = self.node(tag, nth);
        self.read(|p, _| {
            p.field(id).map(|n| Note {
                required: n.required,
                error: n.error.clone(),
                description: n.description.clone(),
            })
        })
    }

    /// The error under the `nth` `tag` field, if any.
    pub fn error(&mut self, tag: &str, nth: usize) -> Option<String> {
        self.note(tag, nth).and_then(|n| n.error)
    }

    /// What the `nth` form says under its fields (`ViewPane::form_note`).
    pub fn form_note(&mut self, nth: usize) -> Option<&'static str> {
        let id = self.node("Form", nth);
        self.read(|p, _| p.form_note(id))
    }

    /// The text the library's text elements painted in the last frame, in paint order; with
    /// `alternative`, the text a reader hears for a picture or an icon instead.
    pub fn painted(&mut self, alternative: bool) -> Vec<String> {
        self.cx
            .update_window(self.h, |_, window, _| {
                ui::base::test_support::texts(window)
                    .into_iter()
                    .filter(|t| t.is_alternative() == alternative)
                    .map(|t| t.text().to_string())
                    .collect()
            })
            .expect("window")
    }

    /// A hash of the window's pixels: two windows that draw alike give the same number. For
    /// what draws no text a test can read (initials, key caps, bullets, shimmer).
    pub fn picture(&mut self) -> u64 {
        let img = self.cx.capture_screenshot(self.h).expect("capture");
        img.pixels().fold(17u64, |h, p| {
            h.wrapping_mul(1_000_003)
                .wrapping_add(u64::from(u32::from_le_bytes(p.0)))
        })
    }

    /// Every diagnostic of the view (parse, catalog, runtime).
    pub fn diagnostics(&mut self) -> Vec<Diagnostic> {
        self.read(|p, _| p.diagnostics())
    }

    /// The codes of the diagnostics, in order.
    pub fn codes(&mut self) -> Vec<String> {
        self.diagnostics().into_iter().map(|d| d.code).collect()
    }
}

/// Split "local.a.0" into its parts.
pub fn split(path: &str) -> Vec<String> {
    path.split('.').map(str::to_string).collect()
}

/// A list of strings, as a bound multi-choice holds.
pub fn list(items: &[&str]) -> Value {
    Value::list(items.iter().map(|s| Value::str(*s)).collect())
}

/// A list of numbers.
pub fn nums(items: &[f64]) -> Value {
    Value::list(items.iter().map(|n| Value::Num(*n)).collect())
}
