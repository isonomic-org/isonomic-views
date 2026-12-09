// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! A window with a pane smaller than it and away from its corner, for `contained.rs`. Frames
//! are drawn only as the window would draw them: the next-frame requests are delivered and the
//! window draws what changed, nothing is drawn again by force.

#![allow(dead_code)]

pub mod touch;
pub mod views;

use std::sync::Arc;

use ui::{
    AnyWindowHandle, AppContext, Bounds, Context, Entity, HeadlessAppContext, IntoElement,
    ParentElement, Render, Styled, Window, WindowBounds, WindowOptions, assets::AllAssets, div, px,
    size, test::TestWindowExt,
};
use views_gpui::{FixtureHost, Limits, MemoryStore, Value, ViewPane};
use views_runtime::Frame;

/// The window, and where the pane sits in it: left, top, width, height.
pub const WIN: (f32, f32) = (720., 640.);
pub const PANE: (f32, f32, f32, f32) = (180., 140., 340., 320.);

/// The app's window: the pane in a box, `shift` pixels right of where it starts.
pub struct App {
    pub pane: Entity<ViewPane>,
    pub shift: f32,
}

impl Render for App {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .pl(px(PANE.0 + self.shift))
            .pt(px(PANE.1))
            .child(
                div()
                    .w(px(PANE.2))
                    .h(px(PANE.3))
                    .flex_none()
                    .child(self.pane.clone()),
            )
    }
}

pub type Picture = (Vec<[u8; 4]>, usize, f32);

pub struct Shown {
    pub cx: HeadlessAppContext,
    pub h: AnyWindowHandle,
    pub app: Entity<App>,
    pub pane: Entity<ViewPane>,
    pub shift: f32,
}

impl Shown {
    /// `src` in a pane whose host contains its popups (`required`) or lets them reach over the
    /// window, and which the app contains itself (`app`) or not.
    pub fn with(src: &str, required: bool, app: bool) -> Shown {
        Shown::at(src, required, app, 0.)
    }

    pub fn at(src: &str, required: bool, app: bool, shift: f32) -> Shown {
        let mut cx = HeadlessAppContext::with_platform(
            ui::platform::current_platform(true).text_system(),
            Arc::new(AllAssets),
            ui::platform::current_headless_renderer,
        );
        cx.update(ui::init);
        let host = if required {
            FixtureHost::default().contained()
        } else {
            FixtureHost::default()
        };
        let host = std::rc::Rc::new(host);
        let src = src.to_string();
        let (h, app_entity) = cx
            .update(|cx| {
                cx.set_reduce_motion(true);
                ui::open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(Bounds {
                            origin: Default::default(),
                            size: size(px(WIN.0), px(WIN.1)),
                        })),
                        focus: true,
                        show: false,
                        ..Default::default()
                    },
                    cx,
                    move |_, cx| {
                        let pane = cx.new(|cx| {
                            let mut p = ViewPane::with_host(
                                &src,
                                host,
                                MemoryStore::handle(),
                                Limits::default(),
                            );
                            if app {
                                p.set_contained(true, cx);
                            }
                            p
                        });
                        cx.new(|_| App { pane, shift })
                    },
                )
            })
            .expect("window");
        let pane = cx.update(|cx| app_entity.read(cx).pane.clone());
        let mut s = Shown {
            cx,
            h,
            app: app_entity,
            pane,
            shift,
        };
        // The first frame is drawn, as the window draws it when it opens.
        s.cx.update_window(s.h, |_, window, cx| window.render_frame(cx))
            .expect("frame");
        s.frames();
        s
    }

    /// Let the window draw as it would: it draws what changed, and the frames asked for are
    /// delivered. Nothing is drawn again by force.
    pub fn frames(&mut self) {
        for _ in 0..4 {
            self.cx.run_until_parked();
            self.cx
                .update_window(self.h, |_, window, cx| {
                    window.simulate_next_frame(cx);
                })
                .expect("frame");
        }
        self.cx.run_until_parked();
    }

    /// The window's pixels as they are.
    pub fn capture(&mut self) -> Picture {
        let img = self.cx.capture_screenshot(self.h).expect("capture");
        let width = img.width() as usize;
        let scale = img.width() as f32 / WIN.0;
        (img.pixels().map(|p| p.0).collect(), width, scale)
    }

    pub fn pixels(&mut self) -> Picture {
        self.frames();
        self.capture()
    }

    pub fn with_pane<R>(&mut self, f: impl FnOnce(&ViewPane) -> R) -> R {
        let pane = self.pane.clone();
        self.cx.update(|cx| f(pane.read(cx)))
    }

    /// The element ID of the `nth` node with this tag.
    pub fn eid(&mut self, tag: &str, nth: usize) -> ui::ElementId {
        self.with_pane(|p| {
            let doc = p.runtime().doc();
            let id = doc
                .preorder()
                .into_iter()
                .filter(|id| doc.nodes[id].tag == tag)
                .nth(nth)
                .expect("node");
            p.opener_id(id, &Frame::root())
        })
    }

    pub fn click(&mut self, tag: &str, nth: usize) {
        let id = self.eid(tag, nth);
        self.cx
            .update_window(self.h, |_, window, cx| window.click(id, cx))
            .expect("click");
        self.frames();
    }

    pub fn hover(&mut self, tag: &str, nth: usize) {
        let id = self.eid(tag, nth);
        self.cx
            .update_window(self.h, |_, window, cx| window.hover(id, cx))
            .expect("hover");
        self.frames();
    }

    pub fn press(&mut self, key: &str) {
        self.cx
            .update_window(self.h, |_, window, cx| window.press(key, cx))
            .expect("key");
        self.frames();
    }

    pub fn set(&mut self, path: &str, v: Value) {
        let pane = self.pane.clone();
        self.cx
            .update(|cx| pane.update(cx, |p, cx| p.set_state(path, v, cx)))
            .expect("state");
        self.frames();
    }

    pub fn get(&mut self, path: &str) -> Value {
        let path: Vec<String> = path.split('.').map(String::from).collect();
        self.with_pane(|p| p.runtime().get(&path))
    }

    pub fn popups(&mut self) -> usize {
        self.with_pane(|p| p.contained_popups())
    }

    /// Move the pane `by` pixels right, as the app's own layout would.
    pub fn move_pane(&mut self, by: f32) {
        self.shift += by;
        let (app, shift) = (self.app.clone(), self.shift);
        self.cx.update(|cx| {
            app.update(cx, |a, cx| {
                a.shift = shift;
                cx.notify();
            })
        });
    }

    /// Send a pointer event at a window point.
    pub fn send(&mut self, input: ui::PlatformInput) {
        self.cx
            .update_window(self.h, |_, window, cx| {
                window.dispatch_event(input, cx);
            })
            .expect("event");
        self.frames();
    }
}

/// How many pixels outside the pane (shifted by `shift`), and inside it, differ.
pub fn changed(a: &Picture, b: &Picture, shift: f32) -> (usize, usize) {
    let (pa, width, scale) = a;
    let (x0, y0) = ((PANE.0 + shift) * scale, PANE.1 * scale);
    let (x1, y1) = ((PANE.0 + shift + PANE.2) * scale, (PANE.1 + PANE.3) * scale);
    let (mut outside, mut inside) = (0, 0);
    for (i, (p, q)) in pa.iter().zip(&b.0).enumerate() {
        if p == q {
            continue;
        }
        let (x, y) = ((i % width) as f32 + 0.5, (i / width) as f32 + 0.5);
        if x >= x0 && x < x1 && y >= y0 && y < y1 {
            inside += 1;
        } else {
            outside += 1;
        }
    }
    (outside, inside)
}

/// Open something in a pane the host contains and check it drew inside the pane and nowhere
/// else; `open` returns what it checks about the opened state.
pub fn stays_inside(src: &str, what: &str, open: impl FnOnce(&mut Shown)) -> Shown {
    let mut s = Shown::with(src, true, false);
    let before = s.pixels();
    open(&mut s);
    let after = s.pixels();
    let (outside, inside) = changed(&before, &after, 0.);
    assert!(inside > 0, "the {what} was drawn");
    assert_eq!(
        outside, 0,
        "the {what} drew {outside} pixels outside the pane"
    );
    s
}
