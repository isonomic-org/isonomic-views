// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Shared by the layout and container window tests: a pane in a headless window, ways to
//! find, press and measure what it drew, and a runner that keeps going past a failed case.

#![allow(dead_code)]

use std::{rc::Rc, sync::Arc};

use ui::{
    AnyWindowHandle, AppContext, Bounds, ElementId, Entity, HeadlessAppContext, Pixels,
    WindowBounds, WindowOptions,
    assets::AllAssets,
    size,
    test::{ElementSnapshot, TestQueryExt, TestWindowExt},
};
use views_expr::Value;
use views_gpui::ViewPane;
use views_ir::{Edit, Limits, NodeId};
use views_runtime::{DenyAll, Frame, MemoryStore};

/// A view drawn in a window that is never shown.
pub struct Shown {
    pub cx: HeadlessAppContext,
    pub h: AnyWindowHandle,
    pub pane: Entity<ViewPane>,
}

impl Shown {
    /// `src` in a window `w` by `h` logical pixels.
    pub fn new(src: &str, w: f32, h: f32) -> Self {
        let pane = ViewPane::with_host(
            src,
            Rc::new(DenyAll),
            MemoryStore::handle(),
            Limits::default(),
        );
        Self::with_pane(pane, w, h)
    }

    pub fn with_pane(pane: ViewPane, w: f32, h: f32) -> Self {
        let mut cx = HeadlessAppContext::with_platform(
            ui::platform::current_platform(true).text_system(),
            Arc::new(AllAssets),
            ui::platform::current_headless_renderer,
        );
        cx.update(ui::init);
        let (handle, pane) = cx
            .update(|cx| {
                cx.set_reduce_motion(true);
                ui::open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(Bounds {
                            origin: Default::default(),
                            size: size(ui::px(w), ui::px(h)),
                        })),
                        focus: false,
                        show: false,
                        ..Default::default()
                    },
                    cx,
                    |_, cx| cx.new(|_| pane),
                )
            })
            .expect("window");
        let mut s = Self {
            cx,
            h: handle,
            pane,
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

    /// Ask the pane to draw again, then draw.
    pub fn redraw(&mut self) {
        let pane = self.pane.clone();
        self.cx.update(|cx| pane.update(cx, |_, cx| cx.notify()));
        self.frames();
    }

    /// Act on the window, then draw.
    pub fn window(&mut self, act: impl FnOnce(&mut ui::Window, &mut ui::App)) {
        self.cx
            .update_window(self.h, |_, window, cx| act(window, cx))
            .expect("window");
        self.frames();
    }

    /// Read the pane.
    pub fn read<R>(&mut self, f: impl FnOnce(&ViewPane) -> R) -> R {
        let pane = self.pane.clone();
        self.cx.update(|cx| f(pane.read(cx)))
    }

    /// The `nth` node with this tag, in document order.
    pub fn try_node(&mut self, tag: &str, nth: usize) -> Option<NodeId> {
        self.read(|p| {
            let doc = p.runtime().doc();
            doc.preorder()
                .into_iter()
                .filter(|id| doc.nodes[id].tag == tag)
                .nth(nth)
        })
    }

    pub fn node(&mut self, tag: &str, nth: usize) -> NodeId {
        self.try_node(tag, nth)
            .unwrap_or_else(|| panic!("no <{tag}> number {nth}"))
    }

    pub fn count(&mut self, tag: &str) -> usize {
        self.read(|p| {
            p.runtime()
                .doc()
                .nodes
                .values()
                .filter(|n| n.tag == tag)
                .count()
        })
    }

    /// The element ID of the `nth` `tag` node outside any loop.
    pub fn eid(&mut self, tag: &str, nth: usize) -> ElementId {
        let id = self.node(tag, nth);
        self.read(|p| p.opener_id(id, &Frame::root()))
    }

    /// The element ID of the `slot`-th text a node draws (a card's title is 0, its
    /// description 1).
    pub fn text_eid(&mut self, tag: &str, nth: usize, slot: usize) -> ElementId {
        let ElementId::Name(base) = self.eid(tag, nth) else {
            panic!("a named id")
        };
        ElementId::Name(format!("{base}-t{slot}").into())
    }

    pub fn snap(&mut self, id: ElementId) -> Option<ElementSnapshot> {
        self.cx
            .update_window(self.h, |_, window, _| window.try_find(id))
            .expect("window")
    }

    pub fn bounds(&mut self, id: ElementId) -> Bounds<Pixels> {
        let s = self.snap(id.clone());
        s.unwrap_or_else(|| panic!("{id:?} was not drawn")).bounds()
    }

    /// Bounds of the `nth` `tag` node's box. A text is measurable when it holds a link
    /// (see [`probe`]): only then does the pane give its box an element ID.
    pub fn text_bounds(&mut self, tag: &str, nth: usize) -> Bounds<Pixels> {
        let id = self.eid(tag, nth);
        self.bounds(id)
    }

    /// A snapshot of part `part` of the `nth` `tag` node.
    pub fn part(&mut self, tag: &str, nth: usize, part: usize) -> Option<ElementSnapshot> {
        let eid = self.eid(tag, nth);
        self.cx
            .update_window(self.h, |_, window, _| {
                window.within(eid).try_find(ElementId::from(part))
            })
            .expect("window")
    }

    /// The drawn element showing this placeholder.
    pub fn field(&mut self, text: &str) -> ElementSnapshot {
        let all = self
            .cx
            .update_window(self.h, |_, window, _| window.elements())
            .expect("window");
        all.into_iter()
            .find(|e| e.placeholder() == Some(text))
            .unwrap_or_else(|| panic!("no field with placeholder {text:?}"))
    }

    /// Every drawn element that shows this placeholder (a text field).
    pub fn by_placeholder(&mut self, text: &str) -> Bounds<Pixels> {
        self.field(text).bounds()
    }

    /// What the `nth` `tag` node showed in the last frame; None when it was not built.
    pub fn shown(&mut self, tag: &str, nth: usize) -> Option<String> {
        let id = self.try_node(tag, nth)?;
        self.read(|p| p.shown(id).map(str::to_string))
    }

    pub fn state(&mut self, scope: &str, field: &str) -> Value {
        self.read(|p| p.runtime().get(&[scope.into(), field.into()]))
    }

    pub fn local(&mut self, field: &str) -> Value {
        self.state("local", field)
    }

    pub fn codes(&mut self) -> Vec<String> {
        self.read(|p| p.diagnostics().into_iter().map(|d| d.code).collect())
    }

    pub fn append(&mut self, chunk: &str) {
        let pane = self.pane.clone();
        self.cx
            .update(|cx| pane.update(cx, |p, cx| p.append(chunk, cx)));
        self.frames();
    }

    pub fn edit(&mut self, find: &str, replace: &str) {
        let pane = self.pane.clone();
        let edit = Edit {
            find: find.into(),
            replace: replace.into(),
        };
        self.cx
            .update(|cx| pane.update(cx, |p, cx| p.apply_edits(&[edit], cx)))
            .expect("edit");
        self.frames();
    }

    /// Press part `part` (a tab's index) of the `nth` `tag` node.
    pub fn click_part(&mut self, tag: &str, nth: usize, part: usize) {
        let eid = self.eid(tag, nth);
        self.window(move |window, cx| window.within(eid).click(ElementId::from(part), cx));
    }

    pub fn click(&mut self, tag: &str, nth: usize) {
        let eid = self.eid(tag, nth);
        self.window(move |window, cx| window.click(eid, cx));
    }

    /// A key to whatever has focus.
    pub fn key(&mut self, key: &'static str) {
        self.window(|window, cx| window.press(key, cx));
    }

    pub fn frame_count(&mut self) -> u64 {
        self.read(|p| p.frames())
    }
}

/// A text whose box can be measured: a `Text` holding one link, with `class`.
pub fn probe(label: &str, class: &str) -> String {
    if class.is_empty() {
        format!("<Text><Link>{label}</Link></Text>")
    } else {
        format!("<Text class=\"{class}\"><Link>{label}</Link></Text>")
    }
}

/// Logical pixels as a plain number.
pub fn f(p: Pixels) -> f32 {
    f32::from(p)
}

/// Run every case, one line each, and exit non-zero when any failed. A first argument that
/// is not a flag picks the cases whose name contains it.
pub fn run(cases: &[(&str, fn())]) {
    let filter = std::env::args().skip(1).find(|a| !a.starts_with('-'));
    std::panic::set_hook(Box::new(|_| {}));
    let mut failed = 0;
    let mut ran = 0;
    for (name, case) in cases {
        if filter.as_deref().is_some_and(|f| !name.contains(f)) {
            continue;
        }
        ran += 1;
        match std::panic::catch_unwind(case) {
            Ok(()) => println!("case {name} ... ok"),
            Err(e) => {
                failed += 1;
                let msg = e
                    .downcast_ref::<String>()
                    .cloned()
                    .or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string()))
                    .unwrap_or_else(|| "panicked".into());
                println!("case {name} ... FAILED: {}", msg.replace('\n', " "));
            }
        }
    }
    println!("\n{} passed; {failed} failed", ran - failed);
    if failed > 0 {
        std::process::exit(1);
    }
}
