// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! A view in a headless window, and the pointer and keys a reader uses to select its text.

#![allow(dead_code)]

use std::sync::Arc;

use ui::{
    AnyWindowHandle, AppContext, Bounds, ClipboardItem, CursorStyle, ElementId, Entity,
    HeadlessAppContext, Modifiers, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
    Pixels, PlatformInput, Point, WindowBounds, WindowOptions, assets::AllAssets,
    base::TextSelection, point, px, size, test::TestWindowExt,
};
use views_expr::Value;
use views_gpui::ViewPane;
use views_ir::NodeId;
use views_runtime::Frame;

/// A view drawn in a headless window.
pub struct Shown {
    pub cx: HeadlessAppContext,
    pub h: AnyWindowHandle,
    pub pane: Entity<ViewPane>,
}

/// The whole window, corner to corner: a drag between these covers every block.
pub const TOP: (f32, f32) = (4., 4.);
pub const BOTTOM: (f32, f32) = (716., 896.);

pub fn at(x: f32, y: f32) -> Point<Pixels> {
    point(px(x), px(y))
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
                            size: size(px(720.), px(900.)),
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
        s.settle();
        s
    }

    pub fn frame(&mut self) {
        self.cx
            .update_window(self.h, |_, window, cx| window.render_frame(cx))
            .expect("frame");
    }

    /// Lets every pending task run and draws until the layout is still.
    pub fn settle(&mut self) {
        for _ in 0..3 {
            self.cx.run_until_parked();
            self.frame();
        }
    }

    /// The text the window's selection holds now.
    pub fn selected(&mut self) -> String {
        self.cx
            .update_window(self.h, |_, window, cx| {
                TextSelection::selected_text(window, cx)
            })
            .expect("selection")
    }

    /// Press at `from`, move to `to`, release; then the selected text.
    pub fn drag(&mut self, from: Point<Pixels>, to: Point<Pixels>) -> String {
        self.cx
            .update_window(self.h, |_, window, cx| window.drag(from, to, cx))
            .expect("drag");
        self.settle();
        self.selected()
    }

    /// A drag over the whole window.
    pub fn drag_all(&mut self) -> String {
        self.drag(at(TOP.0, TOP.1), at(BOTTOM.0, BOTTOM.1))
    }

    pub fn send(&mut self, input: PlatformInput) {
        self.cx
            .update_window(self.h, |_, window, cx| {
                window.dispatch_event(input, cx);
            })
            .expect("event");
        self.settle();
    }

    pub fn move_to(&mut self, position: Point<Pixels>, button: Option<MouseButton>) {
        self.send(PlatformInput::MouseMove(MouseMoveEvent {
            position,
            pressed_button: button,
            modifiers: Modifiers::default(),
        }));
    }

    pub fn down(&mut self, position: Point<Pixels>, clicks: usize, modifiers: Modifiers) {
        self.send(PlatformInput::MouseDown(MouseDownEvent {
            button: MouseButton::Left,
            position,
            modifiers,
            click_count: clicks,
            first_mouse: false,
        }));
    }

    pub fn up(&mut self, position: Point<Pixels>, clicks: usize, modifiers: Modifiers) {
        self.send(PlatformInput::MouseUp(MouseUpEvent {
            button: MouseButton::Left,
            position,
            modifiers,
            click_count: clicks,
        }));
    }

    /// One press and release of `clicks` clicks at `position`; then the selected text.
    pub fn click(
        &mut self,
        position: Point<Pixels>,
        clicks: usize,
        modifiers: Modifiers,
    ) -> String {
        self.move_to(position, None);
        self.down(position, clicks, modifiers);
        self.up(position, clicks, modifiers);
        self.selected()
    }

    /// A double click: the platform sends a first click, then a second with a count of two.
    pub fn double_click(&mut self, position: Point<Pixels>) -> String {
        self.click(position, 1, Modifiers::default());
        self.click(position, 2, Modifiers::default())
    }

    /// A triple click, sent the way the platform sends it.
    pub fn triple_click(&mut self, position: Point<Pixels>) -> String {
        self.double_click(position);
        self.click(position, 3, Modifiers::default())
    }

    pub fn shift_click(&mut self, position: Point<Pixels>) -> String {
        self.click(position, 1, Modifiers::shift())
    }

    /// Sends a key the way the keyboard does, such as `"shift-right"`.
    pub fn press(&mut self, key: &str) {
        let key = key.to_string();
        self.cx
            .update_window(self.h, |_, window, cx| window.press(&key, cx))
            .expect("key");
        self.settle();
    }

    /// The platform's copy shortcut, then what the clipboard holds.
    pub fn copy_by_key(&mut self) -> Option<String> {
        self.press(&platform_key("c"));
        self.cx
            .update(|cx| cx.read_from_clipboard().and_then(|c| c.text()))
    }

    pub fn put_on_clipboard(&mut self, text: &str) {
        let text = text.to_string();
        self.cx
            .update(|cx| cx.write_to_clipboard(ClipboardItem::new_string(text)));
    }

    /// Whether anything in the window holds the keyboard focus.
    pub fn has_focus(&mut self) -> bool {
        self.cx
            .update_window(self.h, |_, window, cx| window.focused(cx).is_some())
            .expect("window")
    }

    /// The `nth` node of a tag, in document order.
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

    /// The element ID of the `nth` node of a tag outside any loop.
    pub fn eid(&mut self, tag: &str, nth: usize) -> ElementId {
        let id = self.node(tag, nth);
        let pane = self.pane.clone();
        self.cx
            .update(|cx| pane.read(cx).opener_id(id, &Frame::root()))
    }

    /// The element ID of the `slot`-th text a node draws.
    pub fn text_eid(&mut self, tag: &str, nth: usize, slot: usize) -> ElementId {
        let ElementId::Name(base) = self.eid(tag, nth) else {
            panic!("a named id")
        };
        ElementId::Name(format!("{base}-t{slot}").into())
    }

    /// Where an element was drawn in the last frame, if it was.
    pub fn bounds(&mut self, id: ElementId) -> Option<Bounds<Pixels>> {
        self.cx
            .update_window(self.h, |_, window, _| {
                window.try_find(id).map(|e| e.bounds())
            })
            .expect("window")
    }

    /// The cursor an element asks for over it, if it asks for one.
    pub fn cursor(&mut self, id: ElementId) -> Option<CursorStyle> {
        self.cx
            .update_window(self.h, |_, window, _| {
                window.try_find(id).and_then(|e| e.cursor())
            })
            .expect("window")
    }

    /// The bands of the window, top to bottom and down to `depth`, where a press `x` pixels
    /// from the left edge lands on selectable text: one band per line of text.
    pub fn text_rows(&mut self, x: f32, depth: f32) -> Vec<(f32, f32)> {
        let mut rows: Vec<(f32, f32)> = Vec::new();
        let mut y = 0.;
        while y < depth {
            let p = at(x, y);
            self.cx
                .update_window(self.h, |_, window, cx| {
                    window.dispatch_event(
                        PlatformInput::MouseMove(MouseMoveEvent {
                            position: p,
                            pressed_button: None,
                            modifiers: Modifiers::default(),
                        }),
                        cx,
                    );
                })
                .expect("event");
            self.frame();
            if self.selectable_at(p) {
                match rows.last_mut() {
                    Some(last) if last.1 + 2. >= y => last.1 = y,
                    _ => rows.push((y, y)),
                }
            }
            y += 2.;
        }
        rows
    }

    /// A point in the middle of the `nth` line of selectable text, counted from the top
    /// along `x` pixels from the left edge of the window.
    pub fn on_line(&mut self, nth: usize, x: f32) -> Point<Pixels> {
        let rows = self.text_rows(x, 300.);
        let (top, bottom) = rows[nth];
        at(x, (top + bottom) / 2.)
    }

    /// A point just left of the start of the `nth` line of selectable text.
    pub fn line_start(&mut self, nth: usize) -> Point<Pixels> {
        let p = self.on_line(nth, 30.);
        point(px(4.), p.y)
    }

    /// Whether a press at `position` would start a text selection.
    pub fn selectable_at(&mut self, position: Point<Pixels>) -> bool {
        self.cx
            .update_window(self.h, |_, window, cx| {
                TextSelection::is_selectable_at(position, window, cx)
            })
            .expect("window")
    }

    /// A local value of the view.
    pub fn local(&mut self, name: &str) -> Value {
        let pane = self.pane.clone();
        let name = name.to_string();
        self.cx
            .update(|cx| pane.read(cx).runtime().get(&["local".into(), name]))
    }

    pub fn append(&mut self, chunk: &str) {
        let pane = self.pane.clone();
        let chunk = chunk.to_string();
        self.cx.update(|cx| {
            pane.update(cx, |p, cx| {
                p.append(&chunk, cx);
            })
        });
        self.settle();
    }

    pub fn set_source(&mut self, src: &str) {
        let pane = self.pane.clone();
        let src = src.to_string();
        self.cx.update(|cx| {
            pane.update(cx, |p, cx| {
                p.set_source(&src, cx);
            })
        });
        self.settle();
    }

    pub fn frames(&mut self) -> u64 {
        let pane = self.pane.clone();
        self.cx.update(|cx| pane.read(cx).frames())
    }

    pub fn state_count(&mut self) -> usize {
        let pane = self.pane.clone();
        self.cx.update(|cx| pane.read(cx).state_count())
    }
}

/// A shortcut with the platform's command key: `cmd` on macOS, `ctrl` elsewhere.
pub fn platform_key(key: &str) -> String {
    if cfg!(target_os = "macos") {
        format!("cmd-{key}")
    } else {
        format!("ctrl-{key}")
    }
}

/// Runs the named tests on the main thread, as the engine's own view tests do, and exits
/// with a failure when any failed. The first argument that is not a flag filters by name.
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
