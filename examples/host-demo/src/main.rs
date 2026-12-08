// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Opens the demo app in a window.

use std::rc::Rc;

use ui::AppContext;
use views_host_demo::{DemoApp, OrdersHost};

fn main() {
    ui::application()
        .with_assets(ui::assets::AllAssets)
        .run(|cx| {
            ui::init(cx);
            let options = ui::WindowOptions {
                window_bounds: Some(ui::WindowBounds::centered(
                    ui::size(ui::px(720.), ui::px(640.)),
                    cx,
                )),
                ..Default::default()
            };
            let host = Rc::new(OrdersHost::sample());
            if let Err(e) =
                ui::open_window(options, cx, |_, cx| cx.new(|cx| DemoApp::new(host, cx)))
            {
                eprintln!("could not open the demo window: {e}");
            }
        });
}
