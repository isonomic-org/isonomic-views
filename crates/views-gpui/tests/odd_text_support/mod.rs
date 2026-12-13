// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! A view in a headless window for the odd text tests: find a node's element, measure it,
//! point at it, select from it, stream into it.

#![allow(dead_code)]

use std::sync::Arc;

use ui::{
    AnyWindowHandle, AppContext, Bounds, CursorStyle, ElementId, Entity, HeadlessAppContext,
    Modifiers, MouseMoveEvent, Pixels, PlatformInput, Point, WindowBounds, WindowOptions,
    assets::AllAssets, base::TextSelection, px, size, test::TestWindowExt,
};
use views_gpui::ViewPane;
use views_ir::NodeId;
use views_runtime::Frame;

pub struct Shown {
    pub cx: HeadlessAppContext,
    pub h: AnyWindowHandle,
    pub pane: Entity<ViewPane>,
}

impl Shown {
    pub fn new(src: &str) -> Self {
        Self::sized(src, 720., 900.)
    }

    pub fn sized(src: &str, width: f32, height: f32) -> Self {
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
                    |_, cx| cx.new(|_| ViewPane::new(&src)),
                )
            })
            .expect("window");
        let mut s = Self { cx, h, pane };
        s.frames();
        s
    }

    /// Three frames: a paint reports what was cut, and the frame after it draws the link.
    pub fn frames(&mut self) {
        for _ in 0..3 {
            self.cx
                .update_window(self.h, |_, window, cx| window.render_frame(cx))
                .expect("frame");
            self.cx.run_until_parked();
        }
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

    /// The element ID of the `nth` node with `tag`, drawn at the top level.
    pub fn eid(&mut self, tag: &str, nth: usize) -> ElementId {
        let id = self.node(tag, nth);
        self.eid_in(id, &Frame::root())
    }

    pub fn eid_in(&mut self, id: NodeId, frame: &Frame) -> ElementId {
        let pane = self.pane.clone();
        self.cx.update(|cx| pane.read(cx).opener_id(id, frame))
    }

    /// The loop instances of the `nth` `For` node.
    pub fn instances(&mut self, nth: usize) -> Vec<Frame> {
        let id = self.node("For", nth);
        let pane = self.pane.clone();
        self.cx
            .update(|cx| pane.read(cx).runtime().for_frames(id, &Frame::root()))
    }

    /// The ID of the link that opens and closes the cut text drawn as `text`.
    pub fn more_of(text: &ElementId) -> ElementId {
        let ElementId::Name(base) = text else {
            panic!("a named id")
        };
        ElementId::Name(format!("{base}-more").into())
    }

    /// Where an observed element was drawn in the last frame, if it was.
    pub fn bounds(&mut self, id: ElementId) -> Option<Bounds<Pixels>> {
        self.cx
            .update_window(self.h, |_, window, _| {
                window.try_find(id).map(|e| e.bounds())
            })
            .expect("window")
    }

    pub fn snapshot(&mut self, id: ElementId) -> Option<ui::test::ElementSnapshot> {
        self.cx
            .update_window(self.h, |_, window, _| window.try_find(id))
            .expect("window")
    }

    pub fn cursor(&mut self, id: ElementId) -> Option<CursorStyle> {
        self.snapshot(id).and_then(|e| e.cursor())
    }

    pub fn move_to(&mut self, position: Point<Pixels>) {
        self.cx
            .update_window(self.h, |_, window, cx| {
                window.dispatch_event(
                    PlatformInput::MouseMove(MouseMoveEvent {
                        position,
                        pressed_button: None,
                        modifiers: Modifiers::default(),
                    }),
                    cx,
                );
            })
            .expect("event");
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

    pub fn click(&mut self, id: ElementId) {
        self.cx
            .update_window(self.h, |_, window, cx| window.click(id, cx))
            .expect("click");
        self.frames();
    }

    pub fn clamp_counts(&mut self) -> (usize, usize) {
        let pane = self.pane.clone();
        self.cx.update(|cx| pane.read(cx).clamp_counts())
    }

    pub fn shown(&mut self, tag: &str, nth: usize) -> String {
        let id = self.node(tag, nth);
        let pane = self.pane.clone();
        self.cx
            .update(|cx| pane.read(cx).shown(id).unwrap_or_default().to_string())
    }

    pub fn append(&mut self, chunk: &str) {
        let pane = self.pane.clone();
        self.cx
            .update(|cx| pane.update(cx, |p, cx| p.append(chunk, cx)));
        self.frames();
    }

    pub fn edit(&mut self, find: &str, replace: &str) {
        let pane = self.pane.clone();
        let edit = views_ir::Edit::new(find, replace);
        self.cx
            .update(|cx| pane.update(cx, |p, cx| p.apply_edits(&[edit], cx)))
            .expect("the edit applies");
        self.frames();
    }

    pub fn diagnostics(&mut self) -> Vec<String> {
        let pane = self.pane.clone();
        self.cx.update(|cx| {
            pane.read(cx)
                .diagnostics()
                .into_iter()
                .map(|d| d.code)
                .collect()
        })
    }
}

/// Run named tests one after another on this thread, filtered by the first argument, and
/// exit with a failure if any failed. The UI platform must live on the main thread.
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
