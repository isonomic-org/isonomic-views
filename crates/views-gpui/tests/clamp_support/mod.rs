// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! A view drawn in a headless window, with the reads the clamp tests need: what a drag
//! selects, how many texts were cut or opened, the link that opens a cut text, and the
//! bounds and cursor of an element.

#![allow(dead_code)]

use std::sync::Arc;

use ui::{
    AnyWindowHandle, AppContext, Bounds, CursorStyle, ElementId, Entity, HeadlessAppContext,
    Pixels, Point, WindowBounds, WindowOptions,
    assets::AllAssets,
    base::{TextSelection, input::Copy},
    point, px, size,
    test::TestWindowExt,
};
use views_expr::Value;
use views_gpui::ViewPane;
use views_ir::NodeId;
use views_runtime::Frame;

pub const WIDTH: f32 = 720.;
pub const HEIGHT: f32 = 900.;

pub struct Shown {
    pub cx: HeadlessAppContext,
    pub h: AnyWindowHandle,
    pub pane: Entity<ViewPane>,
}

impl Shown {
    pub fn with(src: &str) -> Self {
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
                            size: size(px(WIDTH), px(HEIGHT)),
                        })),
                        focus: false,
                        show: false,
                        ..Default::default()
                    },
                    cx,
                    move |_, cx| cx.new(|_| ViewPane::new(&src)),
                )
            })
            .expect("window");
        let mut s = Self { cx, h, pane };
        s.settle();
        s
    }

    pub fn frame(&mut self) {
        self.cx
            .update_window(self.h, |_, window, cx| window.render_frame(cx))
            .expect("frame");
    }

    /// A paint reports what was cut; the frame after it draws the link.
    pub fn settle(&mut self) {
        for _ in 0..3 {
            self.cx.run_until_parked();
            self.frame();
        }
        self.cx.run_until_parked();
    }

    /// Press at `from`, move to `to`, release; then the selected text.
    pub fn drag(&mut self, from: Point<Pixels>, to: Point<Pixels>) -> String {
        self.cx
            .update_window(self.h, |_, window, cx| window.drag(from, to, cx))
            .expect("drag");
        self.settle();
        self.selected()
    }

    pub fn selected(&mut self) -> String {
        self.cx
            .update_window(self.h, |_, window, cx| {
                TextSelection::selected_text(window, cx)
            })
            .expect("selection")
    }

    /// A drag from the top left corner to the bottom right one.
    pub fn select_all(&mut self) -> String {
        self.drag(
            point(px(4.), px(4.)),
            point(px(WIDTH - 4.), px(HEIGHT - 4.)),
        )
    }

    /// The text the copy shortcut puts on the clipboard.
    pub fn copy(&mut self) -> Option<String> {
        self.cx
            .update(|cx| cx.write_to_clipboard(ui::ClipboardItem::new_string("before".into())));
        self.cx
            .update_window(self.h, |_, window, cx| {
                window.dispatch_action(Box::new(Copy), cx)
            })
            .expect("copy");
        self.cx.run_until_parked();
        self.cx
            .update(|cx| cx.read_from_clipboard().and_then(|c| c.text()))
    }

    /// Texts cut in the last paint, and texts the reader opened.
    pub fn counts(&mut self) -> (usize, usize) {
        self.settle();
        let pane = self.pane.clone();
        self.cx.update(|cx| pane.read(cx).clamp_counts())
    }

    pub fn frames(&mut self) -> u64 {
        let pane = self.pane.clone();
        self.cx.update(|cx| pane.read(cx).frames())
    }

    /// The `nth` node with this tag, in reading order.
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

    /// The frames of the items of a `For`.
    pub fn items(&mut self, for_node: NodeId) -> Vec<Frame> {
        let pane = self.pane.clone();
        self.cx
            .update(|cx| pane.read(cx).runtime().for_frames(for_node, &Frame::root()))
    }

    fn base(&mut self, id: NodeId, frame: &Frame) -> String {
        let pane = self.pane.clone();
        let eid = self.cx.update(|cx| pane.read(cx).opener_id(id, frame));
        let ElementId::Name(base) = eid else {
            panic!("a named id")
        };
        base.to_string()
    }

    /// The link under a clamped text that opens and closes it.
    pub fn more(&mut self, id: NodeId, frame: &Frame) -> ElementId {
        ElementId::Name(format!("{}-more", self.base(id, frame)).into())
    }

    /// The text element of a node.
    pub fn text_el(&mut self, id: NodeId, frame: &Frame) -> ElementId {
        ElementId::Name(format!("{}-t0", self.base(id, frame)).into())
    }

    pub fn bounds(&mut self, id: ElementId) -> Option<Bounds<Pixels>> {
        self.cx
            .update_window(self.h, |_, window, _| {
                window.try_find(id).map(|e| e.bounds())
            })
            .expect("window")
    }

    pub fn cursor(&mut self, id: ElementId) -> Option<CursorStyle> {
        self.cx
            .update_window(self.h, |_, window, _| {
                window.try_find(id).and_then(|e| e.cursor())
            })
            .expect("window")
    }

    /// Whether an element with this ID was drawn in the last frame.
    pub fn shows(&mut self, id: ElementId) -> bool {
        self.bounds(id).is_some()
    }

    /// What each drawn line shows, read by a drag along it from the left edge of the window
    /// to the right one, every 5 pixels from `from` down; lines are grouped by the `END`
    /// texts that follow them, and the scan stops after `blocks` of them.
    pub fn blocks(&mut self, from: f32, blocks: usize) -> Vec<Vec<String>> {
        let mut out = vec![Vec::new()];
        let mut last = String::new();
        let mut y = from;
        while y < HEIGHT && out.len() <= blocks {
            let line = self.drag(point(px(2.), px(y)), point(px(WIDTH - 2.), px(y)));
            if !line.is_empty() && line != last {
                if line == "END" {
                    out.push(Vec::new());
                } else {
                    out.last_mut().expect("a block").push(line.clone());
                }
                last = line;
            }
            y += 5.;
        }
        out.truncate(blocks);
        assert_eq!(out.len(), blocks, "found {out:?}");
        out
    }

    pub fn click(&mut self, id: ElementId) {
        self.cx
            .update_window(self.h, |_, window, cx| window.click(id, cx))
            .expect("click");
        self.settle();
    }

    /// A press and release at one point.
    pub fn tap(&mut self, at: Point<Pixels>) {
        self.drag(at, at);
    }

    pub fn get(&mut self, path: &[&str]) -> Value {
        let pane = self.pane.clone();
        let path: Vec<String> = path.iter().map(|p| p.to_string()).collect();
        self.cx.update(|cx| pane.read(cx).runtime().get(&path))
    }

    pub fn hovered_link(&mut self) -> Option<NodeId> {
        let pane = self.pane.clone();
        self.cx.update(|cx| pane.read(cx).hovered_link())
    }

    pub fn set_source(&mut self, src: &str) {
        let pane = self.pane.clone();
        self.cx.update(|cx| {
            pane.update(cx, |p, cx| {
                p.set_source(src, cx);
            })
        });
        self.settle();
    }

    pub fn append(&mut self, chunk: &str) {
        let pane = self.pane.clone();
        self.cx.update(|cx| {
            pane.update(cx, |p, cx| {
                p.append(chunk, cx);
            })
        });
        self.settle();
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

/// Run named tests on the main thread, one after another, and exit 1 when one failed.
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
