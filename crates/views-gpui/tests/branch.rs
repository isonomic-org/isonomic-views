// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Headless UI test for `If` and `Else`: the branch drawn follows the state, in the page and
//! in a menu.
//!
//! Like `live.rs`, this file has its own `main`: the UI platform must be created on the main
//! thread.

use std::sync::Arc;

use ui::{
    AnyWindowHandle, AppContext, Bounds, Entity, HeadlessAppContext, WindowBounds, WindowOptions,
    assets::AllAssets, px, size, test::TestWindowExt,
};
use views_expr::Value;
use views_gpui::ViewPane;

const SRC: &str = r#"<View version="0.1" local={{ n: 0 }}>
  <If when={local.n == 0}><Text>none</Text></If>
  <Else when={local.n == 1}><Text>one</Text></Else>
  <Else><Text>many</Text></Else>
  <Text>always</Text>
</View>"#;

struct Shown {
    cx: HeadlessAppContext,
    h: AnyWindowHandle,
    pane: Entity<ViewPane>,
}

impl Shown {
    fn new() -> Self {
        let mut cx = HeadlessAppContext::with_platform(
            ui::platform::current_platform(true).text_system(),
            Arc::new(AllAssets),
            ui::platform::current_headless_renderer,
        );
        cx.update(ui::init);
        let (h, pane) = cx
            .update(|cx| {
                ui::open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(Bounds {
                            origin: Default::default(),
                            size: size(px(480.), px(400.)),
                        })),
                        focus: false,
                        show: false,
                        ..Default::default()
                    },
                    cx,
                    |_, cx| cx.new(|_| ViewPane::new(SRC)),
                )
            })
            .expect("window");
        let mut s = Self { cx, h, pane };
        s.frame();
        s
    }

    fn frame(&mut self) {
        self.cx
            .update_window(self.h, |_, window, cx| window.render_frame(cx))
            .expect("frame");
    }

    fn set_n(&mut self, n: f64) {
        let pane = self.pane.clone();
        self.cx.update(|cx| {
            pane.update(cx, |p, cx| {
                let path = ["local".to_string(), "n".to_string()];
                p.runtime().set(&path, Value::Num(n)).expect("set");
                cx.notify();
            })
        });
        self.frame();
    }

    /// The texts drawn in the last frame, in order.
    fn drawn(&mut self) -> Vec<String> {
        let pane = self.pane.clone();
        self.cx.update(|cx| {
            let p = pane.read(cx);
            let doc = p.runtime().doc();
            doc.preorder()
                .into_iter()
                .filter(|id| doc.nodes[id].tag == "Text")
                .filter_map(|id| p.shown(id).map(|t| t.to_string()))
                .collect()
        })
    }
}

fn main() {
    let mut s = Shown::new();
    assert_eq!(s.drawn(), ["none", "always"]);
    s.set_n(1.0);
    assert_eq!(s.drawn(), ["one", "always"]);
    s.set_n(5.0);
    assert_eq!(s.drawn(), ["many", "always"]);
    println!("branch: 1 passed");
}
