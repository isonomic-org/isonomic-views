// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The levels of a `Heading`: each of the four is its own size, largest first, no level is
//! level 2, and a computed level outside them draws at the nearest one.
//!
//! A paragraph that holds a link is drawn as an element the test can find by its node, so
//! each heading here holds a link to be measured.
//!
//! Like `live.rs`, this file has its own `main`: the UI platform must be created on the main
//! thread.

mod runner;

use std::sync::Arc;

use ui::{
    AnyWindowHandle, AppContext, Bounds, Entity, HeadlessAppContext, WindowBounds, WindowOptions,
    assets::AllAssets, px, size, test::TestWindowExt,
};
use views_gpui::ViewPane;
use views_runtime::Frame;

struct Shown {
    cx: HeadlessAppContext,
    h: AnyWindowHandle,
    pane: Entity<ViewPane>,
}

impl Shown {
    fn new(src: &str) -> Self {
        let mut cx = HeadlessAppContext::with_platform(
            ui::platform::current_platform(true).text_system(),
            Arc::new(AllAssets),
            ui::platform::current_headless_renderer,
        );
        cx.update(ui::init);
        let src = src.to_string();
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
                    |_, cx| cx.new(|_| ViewPane::new(&src)),
                )
            })
            .expect("window");
        let mut s = Self { cx, h, pane };
        for _ in 0..2 {
            s.cx.update_window(s.h, |_, window, cx| window.render_frame(cx))
                .expect("frame");
            s.cx.run_until_parked();
        }
        s
    }

    /// The drawn height of every `Heading`, in reading order.
    fn heights(&mut self) -> Vec<f32> {
        let pane = self.pane.clone();
        let ids = self.cx.update(|cx| {
            let pane = pane.read(cx);
            let doc = pane.runtime().doc();
            doc.preorder()
                .into_iter()
                .filter(|id| doc.nodes[id].tag == "Heading")
                .map(|id| pane.opener_id(id, &Frame::root()))
                .collect::<Vec<_>>()
        });
        ids.into_iter()
            .map(|id| {
                self.cx
                    .update_window(self.h, |_, window, _| {
                        window
                            .try_find(id)
                            .map(|e| f32::from(e.bounds().size.height))
                    })
                    .expect("window")
                    .expect("the heading was drawn")
            })
            .collect()
    }
}

fn headings(levels: &[&str]) -> String {
    let rows: String = levels
        .iter()
        .map(|l| format!(r#"<Heading {l}><Link to="doc:a">Budget</Link></Heading>"#))
        .collect();
    format!(r#"<View version="0.1" local={{{{ w: "big", l: 3 }}}}>{rows}</View>"#)
}

fn each_level_is_its_own_size_and_no_level_is_two() {
    let src = headings(&["level={1}", "level={2}", "level={3}", "level={4}", ""]);
    let h = Shown::new(&src).heights();
    assert!(h[..4].windows(2).all(|w| w[0] > w[1]), "heights {h:?}");
    assert_eq!(h[4], h[1], "no level draws as level 2: {h:?}");
}

fn a_level_outside_the_four_draws_at_the_nearest() {
    let src = headings(&[
        "level={1}",
        "level={2}",
        "level={3}",
        "level={4}",
        "level={0}",
        "level={-1}",
        "level={5}",
        "level={1000000000}",
        "level={2.5}",
        r#"level="3""#,
        "level={local.w}",
        "level={0 / 0}",
        "level={local.l}",
    ]);
    let h = Shown::new(&src).heights();
    let want = [h[0], h[0], h[3], h[3], h[1], h[2], h[1], h[1], h[2]];
    assert_eq!(&h[4..], &want, "heights {h:?}");
}

const TESTS: &[(&str, fn())] = &[
    (
        "each_level_is_its_own_size_and_no_level_is_two",
        each_level_is_its_own_size_and_no_level_is_two,
    ),
    (
        "a_level_outside_the_four_draws_at_the_nearest",
        a_level_outside_the_four_draws_at_the_nearest,
    ),
];

fn main() {
    runner::run("headings", TESTS);
}
