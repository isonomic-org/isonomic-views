// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! A view in a headless window, with a host that records what it is asked to open, for the
//! link tests.

#![allow(dead_code)]

use std::{rc::Rc, sync::Arc};

use ui::{
    AnyWindowHandle, AppContext, Bounds, CursorStyle, ElementId, Entity, HeadlessAppContext,
    Modifiers, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, PlatformInput,
    Point, WindowBounds, WindowOptions, assets::AllAssets, base::TextSelection, point, px, size,
    test::TestWindowExt,
};
use views_expr::Value;
use views_gpui::{LinkLook, ViewPane};
use views_ir::{Limits, NodeId};
use views_runtime::{DenyAll, FixtureHost, Frame, Host, MemoryStore};

pub const HAND: Option<CursorStyle> = Some(CursorStyle::PointingHand);

pub struct Shown {
    pub cx: HeadlessAppContext,
    pub h: AnyWindowHandle,
    pub pane: Entity<ViewPane>,
    pub host: Option<Rc<FixtureHost>>,
}

impl Shown {
    /// The view in a window `width` by `height`, with a host that opens everything.
    pub fn new(src: &str, width: f32, height: f32) -> Self {
        let host = Rc::new(FixtureHost::default());
        let as_host: Rc<dyn Host> = host.clone();
        let mut s = Self::open(src, width, height, as_host);
        s.host = Some(host);
        s
    }

    /// The view with the default host, which denies everything.
    pub fn denied(src: &str, width: f32, height: f32) -> Self {
        Self::open(src, width, height, Rc::new(DenyAll))
    }

    fn open(src: &str, width: f32, height: f32, host: Rc<dyn Host>) -> Self {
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
                            size: size(px(width), px(height)),
                        })),
                        focus: false,
                        show: false,
                        ..Default::default()
                    },
                    cx,
                    move |_, cx| {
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
            host: None,
        };
        s.frames();
        s
    }

    pub fn frames(&mut self) {
        for _ in 0..3 {
            self.cx
                .update_window(self.h, |_, window, cx| window.render_frame(cx))
                .expect("frame");
            self.cx.run_until_parked();
        }
    }

    pub fn send(&mut self, input: PlatformInput) {
        self.cx
            .update_window(self.h, |_, window, cx| {
                window.dispatch_event(input, cx);
            })
            .expect("event");
        self.frames();
    }

    pub fn move_to(&mut self, position: Point<Pixels>, pressed_button: Option<MouseButton>) {
        self.send(PlatformInput::MouseMove(MouseMoveEvent {
            position,
            pressed_button,
            modifiers: Modifiers::default(),
        }));
    }

    pub fn down(&mut self, position: Point<Pixels>) {
        self.send(PlatformInput::MouseDown(MouseDownEvent {
            button: MouseButton::Left,
            position,
            modifiers: Modifiers::default(),
            click_count: 1,
            first_mouse: false,
        }));
    }

    pub fn up(&mut self, position: Point<Pixels>) {
        self.send(PlatformInput::MouseUp(MouseUpEvent {
            button: MouseButton::Left,
            position,
            modifiers: Modifiers::default(),
            click_count: 1,
        }));
    }

    /// Move to `at`, press and release there.
    pub fn click(&mut self, at: Point<Pixels>) {
        self.move_to(at, None);
        self.down(at);
        self.up(at);
    }

    /// Send one key to whatever has the focus.
    pub fn key(&mut self, key: &str) {
        self.cx
            .update_window(self.h, |_, window, cx| window.press(key, cx))
            .expect("key");
        self.frames();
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

    pub fn eid(&mut self, tag: &str, nth: usize) -> ElementId {
        let id = self.node(tag, nth);
        let pane = self.pane.clone();
        self.cx
            .update(|cx| pane.read(cx).opener_id(id, &Frame::root()))
    }

    pub fn cursor(&mut self, id: ElementId) -> Option<CursorStyle> {
        self.cx
            .update_window(self.h, |_, window, _| window.find(id).cursor())
            .expect("window")
    }

    pub fn bounds(&mut self, id: ElementId) -> Bounds<Pixels> {
        self.cx
            .update_window(self.h, |_, window, _| window.find(id).bounds())
            .expect("window")
    }

    pub fn look(&mut self, link: NodeId) -> LinkLook {
        let pane = self.pane.clone();
        self.cx.update(|cx| pane.read(cx).link_look(link))
    }

    pub fn hovered(&mut self) -> Option<NodeId> {
        let pane = self.pane.clone();
        self.cx.update(|cx| pane.read(cx).hovered_link())
    }

    /// A value of local state.
    pub fn local(&mut self, name: &str) -> Value {
        let pane = self.pane.clone();
        self.cx
            .update(|cx| pane.read(cx).runtime().get(&["local".into(), name.into()]))
    }

    pub fn opened(&self) -> Vec<String> {
        self.host
            .as_ref()
            .map(|h| h.opened.borrow().clone())
            .unwrap_or_default()
    }

    pub fn set_source(&mut self, src: &str) {
        let pane = self.pane.clone();
        self.cx.update(|cx| {
            pane.update(cx, |p, cx| {
                p.set_source(src, cx);
            })
        });
        self.frames();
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

    /// Points over `b` on a grid `step` pixels apart, row by row, at which the pointer is over
    /// `link`; the pointer is moved to each point on the way.
    pub fn points_over(
        &mut self,
        b: Bounds<Pixels>,
        link: NodeId,
        step: f32,
    ) -> Vec<Point<Pixels>> {
        let mut found = Vec::new();
        let (w, h) = (f32::from(b.size.width), f32::from(b.size.height));
        let mut y = 2.;
        while y < h {
            let mut x = 1.;
            while x < w {
                let p = point(b.origin.x + px(x), b.origin.y + px(y));
                self.move_to(p, None);
                if self.hovered() == Some(link) {
                    found.push(p);
                }
                x += step;
            }
            y += step;
        }
        found
    }

    /// The first point over `b` at which the pointer is over `link`.
    pub fn first_over(&mut self, b: Bounds<Pixels>, link: NodeId) -> Option<Point<Pixels>> {
        let (w, h) = (f32::from(b.size.width), f32::from(b.size.height));
        let mut y = 2.;
        while y < h {
            let mut x = 1.;
            while x < w {
                let p = point(b.origin.x + px(x), b.origin.y + px(y));
                self.move_to(p, None);
                if self.hovered() == Some(link) {
                    return Some(p);
                }
                x += 4.;
            }
            y += 6.;
        }
        None
    }
}

/// A view with local state `n` and `id` around `body`.
pub fn view(body: &str) -> String {
    format!("<View version=\"0.1\" local={{{{ n: 0, id: 7 }}}}>\n  {body}\n</View>")
}

pub const ACTIONS: &str = "<Text>Read the <Link onClick={set(local.n, local.n + 1)}>billing <Em>terms</Em></Link> now.</Text>";

pub const TOUCHING: &str =
    "<Text><Link to=\"doc:a\">one</Link><Link to=\"doc:b\">two</Link></Text>";

pub const LONG: &str = r#"<View version="0.1" local={{ n: 0 }}>
  <Text>You have <Strong>twelve seats</Strong> at <Strike>sixty</Strike> <Strong>forty nine</Strong> dollars each, so the <Em>next invoice</Em> is <Link to="doc:i">large</Link>.</Text>
  <Text><Link to="doc:x">x</Link></Text>
  <Text>Start <Link onClick={set(local.n, local.n + 1)}>a link that is long enough to wrap over two lines</Link> end.</Text>
</View>"#;

pub const SENTENCE: &str =
    "You have twelve seats at sixty forty nine dollars each, so the next invoice is large.";

pub fn window(body: &str) -> Shown {
    Shown::new(&view(body), 720., 600.)
}

/// The first point over link `nth` inside paragraph `text`.
pub fn over(s: &mut Shown, text: usize, nth: usize) -> Point<Pixels> {
    let para = s.eid("Text", text);
    let b = s.bounds(para);
    let link = s.node("Link", nth);
    s.first_over(b, link).expect("the pointer reaches the link")
}
