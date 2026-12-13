// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! A view drawn in a headless window for the `Kbd` and `Badge` tests: the text a drag
//! selects, and the drawn pixels, compared only with each other (never with a colour).

#![allow(dead_code)]

use std::{rc::Rc, sync::Arc};

use ui::{
    AnyWindowHandle, AppContext, Bounds, ElementId, Entity, HeadlessAppContext, Pixels, Point,
    WindowBounds, WindowOptions, assets::AllAssets, base::TextSelection, point, px, size,
    test::TestWindowExt,
};
use views_ir::{Limits, NodeId};
use views_runtime::{DenyAll, Frame, Host, MemoryStore};

use views_gpui::ViewPane;

pub struct Shown {
    pub cx: HeadlessAppContext,
    pub h: AnyWindowHandle,
    pub pane: Entity<ViewPane>,
    pub width: f32,
    pub height: f32,
}

/// A view's body wrapped in a `View` root.
pub fn view(body: &str) -> String {
    format!("<View version=\"0.1\" local={{{{ n: 0, t: \"plum\" }}}}>{body}</View>")
}

impl Shown {
    pub fn new(body: &str) -> Self {
        Self::sized(body, 400., 300., Rc::new(DenyAll))
    }

    pub fn sized(body: &str, width: f32, height: f32, host: Rc<dyn Host>) -> Self {
        let src = view(body);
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
                            size: size(px(width), px(height)),
                        })),
                        focus: false,
                        show: false,
                        ..Default::default()
                    },
                    cx,
                    |_, cx| {
                        cx.new(|_| {
                            ViewPane::with_host(
                                &src,
                                host,
                                MemoryStore::handle(),
                                Limits::default(),
                            )
                        })
                    },
                )
            })
            .expect("window");
        let mut s = Self {
            cx,
            h,
            pane,
            width,
            height,
        };
        s.frames();
        s
    }

    /// Draw until what a paint reported (a cut, a picture) is drawn too.
    pub fn frames(&mut self) {
        for _ in 0..3 {
            self.cx
                .update_window(self.h, |_, window, cx| window.render_frame(cx))
                .expect("frame");
            self.cx.run_until_parked();
        }
    }

    /// Press at `from`, move to `to`, release; then the selected text.
    pub fn drag(&mut self, from: Point<Pixels>, to: Point<Pixels>) -> String {
        self.cx
            .update_window(self.h, |_, window, cx| window.drag(from, to, cx))
            .expect("drag");
        self.frames();
        self.cx
            .update_window(self.h, |_, window, cx| {
                TextSelection::selected_text(window, cx)
            })
            .expect("selection")
    }

    /// The text of a drag over the whole window.
    pub fn all(&mut self) -> String {
        let end = point(px(self.width - 4.), px(self.height - 4.));
        self.drag(point(px(2.), px(2.)), end)
    }

    /// The text of a drag over the top `h` logical pixels of the window.
    pub fn top(&mut self, h: f32) -> String {
        self.drag(point(px(2.), px(2.)), point(px(self.width - 4.), px(h)))
    }

    pub fn node(&mut self, tag: &str, nth: usize) -> NodeId {
        let pane = self.pane.clone();
        self.cx.update(|cx| {
            let doc = pane.read(cx).runtime().doc();
            doc.preorder()
                .into_iter()
                .filter(|id| doc.nodes[id].tag == tag)
                .nth(nth)
                .expect("node")
        })
    }

    /// The element ID the renderer gives the first instance of a node.
    pub fn eid(&mut self, tag: &str, nth: usize) -> ElementId {
        let id = self.node(tag, nth);
        let pane = self.pane.clone();
        self.cx
            .update(|cx| pane.read(cx).opener_id(id, &Frame::root()))
    }

    /// The ID of a part of a node's element: `<element ID>-<part>`.
    pub fn part(&mut self, tag: &str, part: &str) -> ElementId {
        let ElementId::Name(base) = self.eid(tag, 0) else {
            panic!("a named id")
        };
        ElementId::Name(format!("{base}-{part}").into())
    }

    pub fn found(&mut self, id: ElementId) -> bool {
        self.cx
            .update_window(self.h, |_, window, _| window.try_find(id).is_some())
            .expect("window")
    }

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

    pub fn pic(&mut self) -> Pic {
        let img = self.cx.capture_screenshot(self.h).expect("screenshot");
        let (w, h) = img.dimensions();
        let mut px = Vec::with_capacity((w * h) as usize);
        for y in 0..h {
            for x in 0..w {
                px.push(img.get_pixel(x, y).0);
            }
        }
        Pic { w, h, px }
    }
}

/// The pixels of a frame, in device pixels.
#[derive(Clone, PartialEq, Eq)]
pub struct Pic {
    pub w: u32,
    pub h: u32,
    pub px: Vec<[u8; 4]>,
}

impl std::fmt::Debug for Pic {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Pic {}x{} ink {:?}", self.w, self.h, self.ink())
    }
}

impl Pic {
    pub fn at(&self, x: u32, y: u32) -> [u8; 4] {
        self.px[(y * self.w + x) as usize]
    }

    /// The window's own background: the bottom right corner, where nothing is drawn.
    pub fn bg(&self) -> [u8; 4] {
        self.at(self.w - 1, self.h - 1)
    }

    /// The box around everything that is not background: `[x0, y0, x1, y1]`, inclusive.
    pub fn ink(&self) -> Option<[u32; 4]> {
        let bg = self.bg();
        let mut b: Option<[u32; 4]> = None;
        for y in 0..self.h {
            for x in 0..self.w {
                if self.at(x, y) != bg {
                    let e = b.get_or_insert([x, y, x, y]);
                    e[0] = e[0].min(x);
                    e[1] = e[1].min(y);
                    e[2] = e[2].max(x);
                    e[3] = e[3].max(y);
                }
            }
        }
        b
    }

    /// How many separate runs of drawn pixels cross row `y`: the key caps on a line.
    pub fn runs(&self, y: u32) -> usize {
        let bg = self.bg();
        let mut runs = 0;
        let mut on = false;
        for x in 0..self.w {
            let ink = self.at(x, y) != bg;
            if ink && !on {
                runs += 1;
            }
            on = ink;
        }
        runs
    }

    /// Runs across the middle row of what is drawn; zero when nothing is.
    pub fn runs_mid(&self) -> usize {
        self.ink()
            .map_or(0, |[_, y0, _, y1]| self.runs((y0 + y1) / 2))
    }

    /// Width of what is drawn, in device pixels.
    pub fn ink_width(&self) -> u32 {
        self.ink().map_or(0, |[x0, _, x1, _]| x1 - x0 + 1)
    }

    /// Rows `y0..y1` of the frame.
    pub fn rows(&self, y0: u32, y1: u32) -> Vec<[u8; 4]> {
        self.px[(y0 * self.w) as usize..(y1.min(self.h) * self.w) as usize].to_vec()
    }
}

/// Run named test functions; a filter argument picks those whose name contains it.
pub fn run(tests: &[(&str, fn())]) {
    let filter = std::env::args().skip(1).find(|a| !a.starts_with('-'));
    let mut failed = Vec::new();
    let mut ran = 0;
    for (name, test) in tests {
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
