// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Two panes in one window, read in different languages: the note a copy shows, from a press
//! after every pane has drawn, and the content of a dialog the window draws after every pane,
//! are in their own reader's language, not that of the pane drawn last. (A chart's axis,
//! painted after every pane has drawn, is tested in `plot_tests.rs`.)
//!
//! The UI platform must be created on the main thread, so this file has its own `main`.

mod runner;

use std::{rc::Rc, sync::Arc};

use ui::{
    AnyWindowHandle, AppContext, Bounds, Context, Entity, HeadlessAppContext, IntoElement,
    ParentElement, Render, Styled, Window, WindowBounds, WindowOptions, assets::AllAssets,
    base::TextSelection, div, point, px, size, test::TestWindowExt,
};
use views_gpui::{FrameClock, ViewPane};
use views_ir::Limits;
use views_runtime::{FixtureHost, HostContext, MemoryStore};

const SRC: &str = r#"<View version="0.1">
  <Button onClick={copy("x")}>Copy</Button>
</View>"#;

/// A dialog open at load, over the window, with a number in a table.
const DIALOG: &str = r#"<View version="0.1" local={{ d: true }}>
  <Dialog bind={local.d} title="Rows">
    <Table rows={[{n: 1234.5}]} columns={[{key: "n", format: "number"}]} />
  </Dialog>
</View>"#;

struct Two(Entity<ViewPane>, Entity<ViewPane>);

impl Render for Two {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(div().w(px(720.)).h(px(400.)).child(self.0.clone()))
            .child(div().w(px(720.)).h(px(400.)).child(self.1.clone()))
    }
}

/// A frame clock that never moves: no frame is cut by real time.
struct Stopped;

impl FrameClock for Stopped {
    fn start(&mut self) {}

    fn elapsed_us(&self) -> u64 {
        0
    }
}

struct Shown {
    cx: HeadlessAppContext,
    h: AnyWindowHandle,
    first: Entity<ViewPane>,
}

fn pane(src: &'static str, ctx: HostContext, cx: &mut ui::App) -> Entity<ViewPane> {
    let host = Rc::new(FixtureHost::default().with_context(ctx));
    cx.new(|_| {
        let mut p = ViewPane::with_host(src, host, MemoryStore::handle(), Limits::default());
        p.set_clock(Box::new(Stopped));
        p
    })
}

impl Shown {
    /// A German pane showing `first`, drawn before an English one showing `SRC`.
    fn new(first: &'static str) -> Self {
        let mut cx = HeadlessAppContext::with_platform(
            ui::platform::current_platform(true).text_system(),
            Arc::new(AllAssets),
            ui::platform::current_headless_renderer,
        );
        cx.update(ui::init);
        let (h, first) = cx
            .update(|cx| {
                cx.set_reduce_motion(true);
                let de = HostContext::default()
                    .with_locale("de-DE")
                    .with_word("copied", "Kopiert");
                let first = pane(first, de, cx);
                let second = pane(SRC, HostContext::default().with_locale("en-US"), cx);
                let f = first.clone();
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
                    move |_, cx| cx.new(|_| Two(f, second)),
                )
                .map(|(h, _)| (h, first))
            })
            .expect("window");
        let mut s = Shown { cx, h, first };
        s.frames();
        s
    }

    fn frames(&mut self) {
        for _ in 0..4 {
            self.cx
                .update_window(self.h, |_, window, cx| window.render_frame(cx))
                .expect("frame");
            self.cx.run_until_parked();
        }
    }

    /// The text a drag over the whole window selects.
    fn text(&mut self) -> String {
        self.cx
            .update_window(self.h, |_, window, cx| {
                window.drag(point(px(2.), px(2.)), point(px(716.), px(896.)), cx);
                window.render_frame(cx);
                TextSelection::selected_text(window, cx)
            })
            .expect("drag")
    }
}

/// Given a German pane drawn before an English one, when the reader presses copy in the
/// German one, then the note says
/// it in German, though the English pane drew last.
fn a_copy_says_so_in_its_own_panes_language() {
    let mut s = Shown::new(SRC);
    let first = s.first.clone();
    s.cx.update(|cx| {
        first.update(cx, |p, cx| {
            let id = (p.runtime().doc().preorder().into_iter())
                .find(|id| p.runtime().doc().nodes[id].tag == "Button")
                .unwrap_or_default();
            p.press(id, cx);
        })
    });
    s.frames();
    let note = s.cx.update(|cx| first.read(cx).newest_note());
    assert_eq!(note.as_deref(), Some("Kopiert"));
}

/// Given a German pane with a dialog open over the window, drawn before an English pane,
/// when the window draws the dialog after both panes, then the number in its table is
/// written the German way, though the English pane drew last.
fn a_dialog_over_the_window_is_in_its_own_panes_locale() {
    let mut s = Shown::new(DIALOG);
    let open = s.cx.update(|cx| s.first.read(cx).open_dialogs());
    assert_eq!(open, 1);
    let text = s.text();
    assert!(text.contains("1.234,50"), "{text:?}");
    assert!(!text.contains("1,234.50"), "{text:?}");
}

fn main() {
    runner::run(
        "two_panes",
        &[
            (
                "a_copy_says_so_in_its_own_panes_language",
                a_copy_says_so_in_its_own_panes_language,
            ),
            (
                "a_dialog_over_the_window_is_in_its_own_panes_locale",
                a_dialog_over_the_window_is_in_its_own_panes_locale,
            ),
        ],
    );
}
