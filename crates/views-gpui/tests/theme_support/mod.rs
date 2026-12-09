// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Shared helpers for the token and theme tests: the theme's tokens in light or dark, the
//! style a class attribute gives an element, a view in a hidden window whose theme can be
//! switched, and the contrast of two colours.

#![allow(dead_code)]

use std::{rc::Rc, sync::Arc};

use ui::{
    AnyWindowHandle, App, AppContext, Bounds, Div, Entity, HeadlessAppContext, Hsla,
    StyleRefinement, Styled, WindowBounds, WindowOptions,
    assets::AllAssets,
    component::{Theme, ThemeMode, WindowExt},
    div, px, size,
    test::TestWindowExt,
};
use views_expr::Value;
use views_gpui::{
    ViewPane, fixtures,
    style::{self, Tokens},
};
use views_ir::{Limits, NodeId};
use views_runtime::{Frame, MemoryStore};

/// A headless app with the library set up, in light or dark.
pub fn app(dark: bool) -> HeadlessAppContext {
    let mut cx = HeadlessAppContext::with_platform(
        ui::platform::current_platform(true).text_system(),
        Arc::new(AllAssets),
        ui::platform::current_headless_renderer,
    );
    cx.update(ui::init);
    cx.update(|cx| set_theme(dark, cx));
    cx
}

pub fn set_theme(dark: bool, cx: &mut App) {
    let mode = if dark {
        ThemeMode::Dark
    } else {
        ThemeMode::Light
    };
    Theme::change(mode, None, cx);
}

/// The renderer's tokens in light or dark.
pub fn tokens(dark: bool) -> Tokens {
    app(dark).update(|cx| style::tokens(cx))
}

/// The style the renderer gives a plain element for this class attribute, in light.
pub fn styled(class: &str) -> StyleRefinement {
    styled_in(class, false)
}

pub fn styled_in(class: &str, dark: bool) -> StyleRefinement {
    app(dark).update(|cx| {
        let mut e = style::apply(div(), Some(class), cx);
        e.style().clone()
    })
}

/// The style of a plain element after `f`, to compare with [`styled`].
pub fn plain(f: impl FnOnce(Div) -> Div) -> StyleRefinement {
    let mut e = f(div());
    e.style().clone()
}

/// The relative luminance of a colour, as the contrast formula defines it.
pub fn luminance(c: Hsla) -> f32 {
    let r = c.to_rgb();
    let lin = |v: f32| {
        if v <= 0.040_45 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * lin(r.r) + 0.7152 * lin(r.g) + 0.0722 * lin(r.b)
}

/// A colour laid over another: what a translucent surface token looks like on the page.
pub fn over(top: Hsla, under: Hsla) -> Hsla {
    let (t, u) = (top.to_rgb(), under.to_rgb());
    let mix = |a: f32, b: f32| a * t.a + b * (1.0 - t.a);
    ui::Rgba {
        r: mix(t.r, u.r),
        g: mix(t.g, u.g),
        b: mix(t.b, u.b),
        a: 1.0,
    }
    .into()
}

/// The contrast ratio of two opaque colours, from 1 to 21.
pub fn contrast(a: Hsla, b: Hsla) -> f32 {
    let (x, y) = (luminance(a), luminance(b));
    let (hi, lo) = if x > y { (x, y) } else { (y, x) };
    (hi + 0.05) / (lo + 0.05)
}

/// A view drawn in a hidden window with the sample host.
pub struct Shown {
    pub cx: HeadlessAppContext,
    pub h: AnyWindowHandle,
    pub pane: Entity<ViewPane>,
}

impl Shown {
    /// `source` at 720 by 900 logical pixels, in light or dark.
    pub fn new(source: &str, dark: bool) -> Shown {
        let mut cx = app(dark);
        let src = source.to_string();
        let (h, pane) = cx
            .update(|cx| {
                cx.set_reduce_motion(true);
                ui::open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(Bounds {
                            origin: Default::default(),
                            size: size(px(720.), px(900.)),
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
                                Rc::new(fixtures::host()),
                                MemoryStore::handle(),
                                Limits::default(),
                            )
                        })
                    },
                )
            })
            .expect("window");
        let mut s = Shown { cx, h, pane };
        s.frames();
        s
    }

    /// Draw until deferred work (opening a dialog, pushing a notification) has landed.
    pub fn frames(&mut self) {
        self.frames_only();
    }

    /// Press at a point in the window, as a reader does.
    pub fn press(&mut self, x: f32, y: f32) {
        let at = ui::point(px(x), px(y));
        self.cx
            .update_window(self.h, |_, window, cx| window.drag(at, at, cx))
            .expect("press");
        self.frames();
    }

    fn frames_only(&mut self) {
        for _ in 0..4 {
            self.cx
                .update_window(self.h, |_, window, cx| window.render_frame(cx))
                .expect("frame");
            self.cx.run_until_parked();
        }
    }

    /// Switch the theme as a host does, and draw again.
    pub fn switch(&mut self, dark: bool) {
        let pane = self.pane.clone();
        self.cx.update(|cx| {
            set_theme(dark, cx);
            pane.update(cx, |_, cx| cx.notify());
        });
        self.frames();
    }

    /// The tokens the renderer would draw with now.
    pub fn tokens(&mut self) -> Tokens {
        self.cx.update(|cx| style::tokens(cx))
    }

    /// The nodes with this tag, in document order.
    pub fn all(&mut self, tag: &str) -> Vec<NodeId> {
        let pane = self.pane.clone();
        self.cx.update(|cx| {
            let doc = pane.read(cx).runtime().doc();
            doc.preorder()
                .into_iter()
                .filter(|id| doc.nodes[id].tag == tag)
                .collect()
        })
    }

    /// Run an event of the `nth` node with this tag, at the top level.
    pub fn dispatch(&mut self, tag: &str, nth: usize, event: &str) {
        let id = self.all(tag)[nth];
        let pane = self.pane.clone();
        let event = event.to_string();
        self.cx.update(|cx| {
            pane.update(cx, |p, cx| {
                p.runtime()
                    .dispatch(id, &event, &Frame::root(), Value::Null);
                cx.notify();
            })
        });
        self.frames();
    }

    /// Diagnostics the pane reports, as (code, node).
    pub fn diagnostics(&mut self) -> Vec<(String, Option<NodeId>)> {
        let pane = self.pane.clone();
        self.cx.update(|cx| {
            pane.read(cx)
                .diagnostics()
                .into_iter()
                .map(|d| (d.code, d.node))
                .collect()
        })
    }

    pub fn codes(&mut self) -> Vec<String> {
        self.diagnostics().into_iter().map(|(c, _)| c).collect()
    }

    /// The last frame ran out of its budget.
    pub fn truncated(&mut self) -> bool {
        let pane = self.pane.clone();
        self.cx.update(|cx| pane.read(cx).truncated())
    }

    /// Dialogs the pane has open, whether the window shows one, and the notifications shown.
    pub fn overlays(&mut self) -> (usize, bool, usize) {
        let pane = self.pane.clone();
        let mine = self.cx.update(|cx| pane.read(cx).open_dialogs());
        let (open, notes) = self
            .cx
            .update_window(self.h, |_, window, cx| {
                (window.has_active_dialog(cx), window.notifications(cx).len())
            })
            .expect("window");
        (mine, open, notes)
    }
}

/// A view with one body.
pub fn view(body: &str) -> String {
    format!("<View version=\"0.1\">\n{body}\n</View>")
}

/// The body drawn in light and in dark: no diagnostic and no cut-short frame in either.
pub fn draws_clean(body: &str) {
    for dark in [false, true] {
        let mut s = Shown::new(&view(body), dark);
        assert!(s.codes().is_empty(), "dark {dark}: {:?}", s.codes());
        assert!(!s.truncated(), "dark {dark}: frame cut short");
    }
}
