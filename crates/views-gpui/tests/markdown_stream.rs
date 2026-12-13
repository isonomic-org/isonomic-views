// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `Markdown` while it streams, drawn in a headless window: no frame shows raw syntax, and
//! the end of the stream draws as the whole body does.
//!
//! Like `select.rs`, this file has its own `main`: the UI platform must be created on the
//! main thread.

use std::{rc::Rc, sync::Arc};

use ui::{
    AnyWindowHandle, AppContext, Bounds, Entity, HeadlessAppContext, Pixels, Point, WindowBounds,
    WindowOptions, assets::AllAssets, base::TextSelection, point, px, size, test::TestWindowExt,
};
use views_gpui::ViewPane;
use views_ir::Limits;
use views_runtime::{FixtureHost, MemoryStore};

struct Shown {
    cx: HeadlessAppContext,
    h: AnyWindowHandle,
    pane: Entity<ViewPane>,
}

impl Shown {
    fn with(src: &str) -> Self {
        let mut cx = HeadlessAppContext::with_platform(
            ui::platform::current_platform(true).text_system(),
            Arc::new(AllAssets),
            ui::platform::current_headless_renderer,
        );
        cx.update(ui::init);
        let host = Rc::new(FixtureHost::default());
        let pane = ViewPane::with_host(src, host, MemoryStore::handle(), Limits::default());
        let (h, pane) = cx
            .update(|cx| {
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
                    |_, cx| cx.new(|_| pane),
                )
            })
            .expect("window");
        let mut s = Self { cx, h, pane };
        s.settle();
        s
    }

    fn frame(&mut self) {
        self.cx
            .update_window(self.h, |_, window, cx| window.render_frame(cx))
            .expect("frame");
    }

    /// Draw, let what the paint asked for arrive, and draw again.
    fn settle(&mut self) {
        for _ in 0..3 {
            self.frame();
            self.cx.run_until_parked();
        }
    }

    fn drag(&mut self, from: Point<Pixels>, to: Point<Pixels>) -> String {
        self.cx
            .update_window(self.h, |_, window, cx| window.drag(from, to, cx))
            .expect("drag");
        self.frame();
        self.cx
            .update_window(self.h, |_, window, cx| {
                TextSelection::selected_text(window, cx)
            })
            .expect("selection")
    }

    /// Everything the window lets a reader select, top to bottom.
    fn all(&mut self) -> String {
        self.drag(point(px(2.), px(2.)), point(px(716.), px(896.)))
    }

    fn append(&mut self, chunk: &str) {
        let pane = self.pane.clone();
        self.cx
            .update(|cx| pane.update(cx, |p, cx| p.append(chunk, cx)));
        self.settle();
    }
}

fn view(body: &str) -> String {
    format!("<View version=\"0.1\">\n  <Markdown>{body}</Markdown>\n  <Text>End</Text>\n</View>")
}

const STREAMED: &str = "Intro **bold** and [a link](doc:x).\n\n| a | b |\n|---|---|\n| 1 | 2 |";

/// Given a view whose `Markdown` body streams in three bytes at a time,
/// when each chunk is drawn and selected, then no frame shows a bold marker, a bracket, a
/// half link target or a table pipe.
fn a_streaming_body_never_shows_raw_syntax() {
    let src = view(STREAMED);
    let mut s = Shown::with("");
    let mut at = 0;
    while at < src.len() {
        let end = (at + 3).min(src.len());
        s.append(&src[at..end]);
        at = end;
        let all = s.all();
        for raw in ["**", "[", "](", "|"] {
            assert!(!all.contains(raw), "after {:?}: {all:?}", &src[..at]);
        }
    }
}

/// Given the same view streamed in chunks and shown whole, when the stream
/// has ended, then both select the same text and the `Markdown` node has one ID throughout.
fn a_streamed_markdown_ends_as_the_whole_one() {
    let src = view(STREAMED);
    let mut whole = Shown::with(&src);
    let want = whole.all();
    let mut s = Shown::with("");
    let mut ids = Vec::new();
    for chunk in src.as_bytes().chunks(7) {
        s.append(std::str::from_utf8(chunk).expect("ascii"));
        let pane = s.pane.clone();
        if let Some(id) = s.cx.update(|cx| pane.read(cx).find("Markdown")) {
            ids.push(id);
        }
    }
    assert!(ids.windows(2).all(|w| w[0] == w[1]), "one ID: {ids:?}");
    assert_eq!(s.all(), want);
}

/// Given bodies cut inside bold text and inside a link, when drawn while streaming, then
/// the bold words show without their markers and the link shows its words.
fn a_cut_body_draws_its_words() {
    for (body, want) in [
        ("Here is some **bold tex", "Here is some bold tex"),
        ("Check out [this lin", "Check out this lin"),
    ] {
        let mut s = Shown::with("");
        s.append(&format!("<View version=\"0.1\"><Markdown>{body}"));
        assert_eq!(s.all().trim_end(), want, "{body:?}");
    }
}

const TESTS: &[(&str, fn())] = &[
    (
        "a_streaming_body_never_shows_raw_syntax",
        a_streaming_body_never_shows_raw_syntax,
    ),
    (
        "a_streamed_markdown_ends_as_the_whole_one",
        a_streamed_markdown_ends_as_the_whole_one,
    ),
    ("a_cut_body_draws_its_words", a_cut_body_draws_its_words),
];

fn main() {
    let filter = std::env::args().skip(1).find(|a| !a.starts_with('-'));
    let mut failed = Vec::new();
    let mut ran = 0;
    for (name, test) in TESTS {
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
