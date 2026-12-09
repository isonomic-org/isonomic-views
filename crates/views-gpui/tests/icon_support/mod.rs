// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Shared helpers for the icon and avatar view tests: a headless window with a pane, the
//! text it painted, its diagnostics, and a runner like the standard harness.

#![allow(dead_code)]

use std::{rc::Rc, sync::Arc};

use ui::{
    AnyWindowHandle, AppContext, Bounds, Entity, HeadlessAppContext, WindowBounds, WindowOptions,
    assets::AllAssets, px, size, test::TestWindowExt,
};
use views_gpui::ViewPane;
use views_ir::{Limits, NodeId};
use views_runtime::{Host, MemoryStore};

/// One piece of text the window painted: the words, and whether they stand in for a picture
/// (alternative text) rather than being drawn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Painted {
    pub text: String,
    pub alternative: bool,
    /// Width and height in whole pixels.
    pub size: (i32, i32),
    /// Left and top in whole pixels.
    pub origin: (i32, i32),
}

pub struct Shown {
    pub cx: HeadlessAppContext,
    pub h: AnyWindowHandle,
    pub pane: Entity<ViewPane>,
}

impl Shown {
    pub fn new(src: &str, host: Rc<dyn Host>) -> Self {
        let mut cx = HeadlessAppContext::with_platform(
            ui::platform::current_platform(true).text_system(),
            Arc::new(AllAssets),
            ui::platform::current_headless_renderer,
        );
        cx.update(ui::init);
        let pane = ViewPane::with_host(src, host, MemoryStore::handle(), Limits::default());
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
                    |_, cx| cx.new(|_| pane),
                )
            })
            .expect("window");
        let mut s = Self { cx, h, pane };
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

    /// Every piece of text the last frame painted, in paint order.
    pub fn painted(&mut self) -> Vec<Painted> {
        self.cx
            .update_window(self.h, |_, window, _| {
                ui::base::test_support::texts(window)
                    .into_iter()
                    .map(|t| {
                        let b = t.bounds();
                        let whole = |p: ui::Pixels| f32::from(p).round() as i32;
                        Painted {
                            text: t.text().to_string(),
                            alternative: t.is_alternative(),
                            size: (whole(b.size.width), whole(b.size.height)),
                            origin: (whole(b.origin.x), whole(b.origin.y)),
                        }
                    })
                    .collect()
            })
            .expect("window")
    }

    /// The text drawn (not alternative) in paint order.
    pub fn drawn(&mut self) -> Vec<String> {
        self.painted()
            .into_iter()
            .filter(|p| !p.alternative)
            .map(|p| p.text)
            .collect()
    }

    /// The alternative text in paint order.
    pub fn alternatives(&mut self) -> Vec<String> {
        self.painted()
            .into_iter()
            .filter(|p| p.alternative)
            .map(|p| p.text)
            .collect()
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

    pub fn diagnostics(&mut self) -> Vec<views_ir::Diagnostic> {
        let pane = self.pane.clone();
        self.cx.update(|cx| pane.read(cx).diagnostics())
    }

    /// What the pane says node `id` shows, as `ViewPane::shown` reports it.
    pub fn shown(&mut self, id: NodeId) -> Option<String> {
        let pane = self.pane.clone();
        self.cx
            .update(|cx| pane.read(cx).shown(id).map(str::to_string))
    }

    pub fn nodes(&mut self, tag: &str) -> Vec<NodeId> {
        let pane = self.pane.clone();
        self.cx.update(|cx| {
            let doc = pane.read(cx).runtime().doc();
            doc.preorder()
                .into_iter()
                .filter(|id| doc.nodes[id].tag == tag)
                .collect()
        })
    }
}

/// Runs every test whose name contains the first non-flag argument, like the standard
/// harness, and exits with a failure code when any failed.
pub fn run(file: &str, tests: &[(&str, fn())]) {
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
        "\n{file}: test result: {verdict}. {} passed; {} failed",
        ran - failed.len(),
        failed.len()
    );
    if !failed.is_empty() {
        std::process::exit(1);
    }
}
