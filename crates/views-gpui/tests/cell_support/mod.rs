// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Helpers shared by the table and list tests: a view in a hidden window, its text as a
//! reader selects it, presses, keys, scrolling, state, roles and a small seeded generator.

#![allow(dead_code)]

use std::{rc::Rc, sync::Arc};

use ui::{
    AnyWindowHandle, AppContext, Bounds, Entity, HeadlessAppContext, InputEvent, Role, ScrollDelta,
    ScrollEvent, WindowBounds, WindowOptions,
    assets::AllAssets,
    base::TextSelection,
    point, px, size,
    test::{TestQueryExt, TestWindowExt},
};
use views_expr::Value;
use views_gpui::{FrameClock, ViewPane};
use views_ir::Limits;
use views_runtime::{DenyAll, Frame, MemoryStore, SharedHandle};

/// The last block of every test view. A drag over the whole window selects up to the start of
/// the last text, so the sentinel keeps the table's own last cell inside the selection.
pub const END: &str = "<Text>end</Text>";

/// A view with `local` state (a record literal, or empty) around `body`, then the sentinel.
pub fn view(local: &str, body: &str) -> String {
    let local = if local.is_empty() {
        String::new()
    } else {
        format!(" local={{{{ {local} }}}}")
    };
    format!("<View version=\"0.1\"{local}>\n{body}\n{END}\n</View>")
}

/// A frame clock that never moves, so a slow machine never cuts a frame short (hermetic).
pub struct StillClock;

impl FrameClock for StillClock {
    fn start(&mut self) {}

    fn elapsed_us(&self) -> u64 {
        0
    }
}

pub struct Shown {
    pub cx: HeadlessAppContext,
    pub h: AnyWindowHandle,
    pub pane: Entity<ViewPane>,
    pub w: f32,
    pub ht: f32,
}

impl Shown {
    pub fn new(src: &str) -> Self {
        Self::sized(src, 720., 1600.)
    }

    pub fn sized(src: &str, w: f32, ht: f32) -> Self {
        Self::limited(src, w, ht, Limits::default())
    }

    /// As [`Shown::sized`] with other limits, such as a smaller list limit.
    pub fn limited(src: &str, w: f32, ht: f32, limits: Limits) -> Self {
        Self::stored(src, w, ht, limits, MemoryStore::handle())
    }

    /// As [`Shown::limited`] over a store that may already hold shared state, such as a list
    /// longer than the list limit, which a view cannot build itself.
    pub fn stored(src: &str, w: f32, ht: f32, limits: Limits, store: SharedHandle) -> Self {
        Self::hosted(src, w, ht, limits, store, Rc::new(DenyAll))
    }

    /// As [`Shown::stored`] with this host, such as one that gives a locale.
    pub fn hosted(
        src: &str,
        w: f32,
        ht: f32,
        limits: Limits,
        store: SharedHandle,
        host: Rc<dyn views_runtime::Host>,
    ) -> Self {
        let mut cx = HeadlessAppContext::with_platform(
            ui::platform::current_platform(true).text_system(),
            Arc::new(AllAssets),
            ui::platform::current_headless_renderer,
        );
        cx.update(ui::init);
        let src = src.to_string();
        let (h, pane) = cx
            .update(|cx| {
                cx.set_reduce_motion(true);
                ui::open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(Bounds {
                            origin: Default::default(),
                            size: size(px(w), px(ht)),
                        })),
                        focus: false,
                        show: false,
                        ..Default::default()
                    },
                    cx,
                    |_, cx| {
                        cx.new(|_| {
                            let mut pane = ViewPane::with_host(&src, host, store, limits);
                            pane.set_clock(Box::new(StillClock));
                            pane
                        })
                    },
                )
            })
            .expect("window");
        let mut s = Self { cx, h, pane, w, ht };
        s.frames();
        s
    }

    pub fn frames(&mut self) {
        for _ in 0..2 {
            self.cx
                .update_window(self.h, |_, window, cx| window.render_frame(cx))
                .expect("frame");
            self.cx.run_until_parked();
        }
    }

    /// Press at one point, move to another, release; then the selected text.
    pub fn drag(&mut self, x0: f32, y0: f32, x1: f32, y1: f32) -> String {
        self.cx
            .update_window(self.h, |_, window, cx| {
                window.drag(point(px(x0), px(y0)), point(px(x1), px(y1)), cx);
                window.render_frame(cx);
                TextSelection::selected_text(window, cx)
            })
            .expect("drag")
    }

    /// Every selectable text of the view in reading order, one per line, without the sentinel.
    pub fn text(&mut self) -> String {
        let all = self.drag(2., 2., self.w - 4., self.ht - 4.);
        // Clear the selection so a later press does not extend it.
        self.drag(self.w - 4., self.ht - 4., self.w - 4., self.ht - 4.);
        all.strip_suffix("\nend")
            .or_else(|| all.strip_suffix("end"))
            .unwrap_or(&all)
            .to_string()
    }

    /// The lines of [`Shown::text`].
    pub fn lines(&mut self) -> Vec<String> {
        self.text().lines().map(str::to_string).collect()
    }

    /// A press and release at one point, as a click.
    pub fn click(&mut self, x: f32, y: f32) {
        self.drag(x, y, x, y);
    }

    /// The text a drag across the whole line at `y` selects.
    pub fn line_at(&mut self, y: f32) -> String {
        let t = self.drag(2., y, self.w - 4., y);
        self.drag(self.w - 4., self.ht - 4., self.w - 4., self.ht - 4.);
        t
    }

    /// The first height, from the top in steps of 3 pixels, whose line starts with `needle`.
    pub fn find_y(&mut self, needle: &str) -> Option<f32> {
        let mut y = 2.;
        while y < self.ht - 4. {
            if self.line_at(y).starts_with(needle) {
                return Some(y);
            }
            y += 3.;
        }
        None
    }

    /// The left edge of the text on the line at `y`: the least x, found by halving to within
    /// half a pixel, from which a drag to the right edge no longer selects the whole of `full`.
    pub fn left_of(&mut self, y: f32, full: &str) -> Option<f32> {
        let (mut lo, mut hi) = (0., self.w / 2.);
        if !self.drag(lo, y, self.w - 4., y).starts_with(full) {
            return None;
        }
        while hi - lo > 0.5 {
            let mid = (lo + hi) / 2.;
            if self.drag(mid, y, self.w - 4., y).starts_with(full) {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        Some(hi)
    }

    pub fn key(&mut self, key: &'static str) {
        self.cx
            .update_window(self.h, |_, window, cx| window.press(key, cx))
            .expect("key");
        self.frames();
    }

    /// Turn the wheel over a point: a positive `dy` moves the content up, as reading down does.
    pub fn wheel(&mut self, x: f32, y: f32, dy: f32) {
        let position = point(px(x), px(y));
        self.cx
            .update_window(self.h, |_, window, cx| {
                window.dispatch_event(
                    ScrollEvent {
                        position,
                        delta: ScrollDelta::Pixels(point(px(0.), px(-dy))),
                        ..Default::default()
                    }
                    .to_platform_input(),
                    cx,
                );
            })
            .expect("wheel");
        self.frames();
    }

    pub fn local(&mut self, field: &str) -> Value {
        let pane = self.pane.clone();
        self.cx
            .update(|cx| pane.read(cx).runtime().get(&["local".into(), field.into()]))
    }

    /// Press the `nth` `Button` of the view, found by its element.
    pub fn press_button(&mut self, nth: usize) {
        let pane = self.pane.clone();
        self.cx
            .update_window(self.h, |_, window, cx| {
                let eid = {
                    let p = pane.read(cx);
                    let doc = p.runtime().doc();
                    let id = doc
                        .preorder()
                        .into_iter()
                        .filter(|id| doc.nodes[id].tag == "Button")
                        .nth(nth)
                        .expect("button");
                    p.opener_id(id, &Frame::root())
                };
                window.click(eid, cx);
            })
            .expect("press");
        self.frames();
    }

    /// Diagnostics as `(code, message, hint)`.
    pub fn diagnostics(&mut self) -> Vec<(String, String, String)> {
        let pane = self.pane.clone();
        self.cx.update(|cx| {
            pane.read(cx)
                .diagnostics()
                .into_iter()
                .map(|d| (d.code, d.message, d.hint.unwrap_or_default()))
                .collect()
        })
    }

    pub fn codes(&mut self) -> Vec<String> {
        self.diagnostics().into_iter().map(|d| d.0).collect()
    }

    /// What the first node with this tag reported in the last frame (a table says "N rows").
    pub fn note(&mut self, tag: &str) -> Option<String> {
        let pane = self.pane.clone();
        self.cx.update(|cx| {
            let p = pane.read(cx);
            p.find(tag).and_then(|id| p.shown(id).map(str::to_string))
        })
    }

    pub fn evals(&mut self) -> u64 {
        let pane = self.pane.clone();
        self.cx.update(|cx| pane.read(cx).runtime().evals())
    }

    pub fn state_count(&mut self) -> usize {
        let pane = self.pane.clone();
        self.cx.update(|cx| pane.read(cx).state_count())
    }

    /// A hash of the window's pixels: two views drawn alike give the same number. For text
    /// that is drawn but cannot be selected (empty texts, list markers).
    pub fn picture(&mut self) -> u64 {
        let img = self.cx.capture_screenshot(self.h).expect("capture");
        img.pixels().fold(17u64, |h, p| {
            let [r, g, b, a] = p.0;
            h.wrapping_mul(1_000_003)
                .wrapping_add(u64::from(u32::from_le_bytes([r, g, b, a])))
        })
    }

    /// The window's pixels, the scale from logical pixels, and the picture's width.
    pub fn pixels(&mut self) -> (Vec<[u8; 4]>, f32, usize) {
        let img = self.cx.capture_screenshot(self.h).expect("capture");
        let width = img.width() as usize;
        let scale = img.width() as f32 / self.w;
        (img.pixels().map(|p| p.0).collect(), scale, width)
    }

    /// The left and right edge, in logical pixels, of what is drawn differently in `other`, a
    /// window of the same size: where one view's text is that the other's lacks.
    pub fn differs_from(&mut self, other: &mut Shown) -> Option<(f32, f32)> {
        let (a, scale, width) = self.pixels();
        let (b, _, _) = other.pixels();
        let xs: Vec<usize> = a
            .iter()
            .zip(&b)
            .enumerate()
            .filter(|(_, (p, q))| p != q)
            .map(|(i, _)| i % width)
            .collect();
        let lo = xs.iter().min()?;
        let hi = xs.iter().max()?;
        Some((*lo as f32 / scale, *hi as f32 / scale))
    }

    /// How many observed elements of the window have this role.
    pub fn roles(&mut self, role: Role) -> usize {
        self.cx
            .update_window(self.h, |_, window, _| window.find_all_by_role(role).len())
            .expect("window")
    }
}

/// A small deterministic generator (xorshift), so property cases need no new dependency.
pub struct Rng(pub u64);

impl Rng {
    pub fn next(&mut self) -> u64 {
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
