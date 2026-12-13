// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Headless pixel tests for `Image`: what an SVG asset may pull in from outside itself. Each
//! test draws one picture alone in a pane 200 wide, so its box starts at the
//! pane's padding, and compares pixels with the pane's own background.
//!
//! Like `live.rs`, this file has its own `main`. It draws offscreen, so it needs the
//! `headless` feature and these lines in `crates/views-gpui/Cargo.toml`:
//!
//! ```toml
//! [[test]]
//! name = "image_pixels"
//! harness = false
//! required-features = ["headless"]
//! ```
//!
//! Run it with `cargo test -p views-gpui --features headless --test image_pixels`.

#[path = "image_support/mod.rs"]
mod image_support;

use std::rc::Rc;

use image_support::Asked;
use views_gpui::headless::{Shot, context, render_after};

const WIDTH: f32 = 200.;
/// The pane's padding, where only the background shows.
const PAD: f32 = 16.;
/// The window's height: room for one 1/1 box.
const HEIGHT: f32 = 400.;

struct Drawn {
    shot: Shot,
    scale: f32,
}

impl Drawn {
    fn new(body: &str, host: Rc<Asked>) -> Drawn {
        let mut cx = context();
        let src = format!("<View version=\"0.1\">\n{body}\n</View>");
        // A fixed height, so the shot is not cropped below the picture.
        let shot =
            render_after(&mut cx, &src, false, WIDTH, host, None, Some(HEIGHT)).expect("drawn");
        let scale = shot.image.width() as f32 / WIDTH;
        Drawn { shot, scale }
    }

    /// The pixel at a point in the pane, in logical pixels.
    fn at(&self, x: f32, y: f32) -> [u8; 4] {
        let p = self
            .shot
            .image
            .get_pixel((x * self.scale) as u32, (y * self.scale) as u32);
        p.0
    }

    fn background(&self) -> [u8; 4] {
        self.at(PAD / 4., PAD / 4.)
    }

    /// The side of a 1/1 box at full width.
    fn side(&self) -> f32 {
        WIDTH - 2. * PAD
    }
}

/// An SVG that is one black square.
const SQUARE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="8" height="8"><rect width="8" height="8" fill="black"/></svg>"#;

/// An SVG that is only an image element pointing at `href`.
fn pointing_at(href: &str) -> Vec<u8> {
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="100" height="100"><image href="{href}" x="0" y="0" width="100" height="100"/></svg>"#
    )
    .into_bytes()
}

fn base64(bytes: &[u8]) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for c in bytes.chunks(3) {
        let n = (c[0] as u32) << 16
            | (*c.get(1).unwrap_or(&0) as u32) << 8
            | *c.get(2).unwrap_or(&0) as u32;
        for i in 0..4 {
            if i <= c.len() {
                out.push(A[(n >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// Given an SVG asset whose only content is `<image href="...">` naming a
/// file on disk (a black square the test wrote), when it is drawn, then the middle of its
/// box shows the background: the file is not read, because a picture may hold only what the
/// host handed over.
fn an_svg_cannot_pull_in_a_file() {
    let path = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("outside-square.svg");
    std::fs::write(&path, SQUARE).expect("write the square");
    let host = Asked::new();
    host.grant("pointer", pointing_at(&path.display().to_string()));
    let d = Drawn::new(
        r#"  <Image asset="pointer" alt="Points at a file" ratio="1/1" />"#,
        host,
    );
    let middle = d.at(WIDTH / 2., PAD + d.side() / 2.);
    assert_eq!(middle, d.background(), "the file was drawn: {middle:?}");
}

/// Given an SVG asset whose `<image href>` is a data URL of the same black
/// square, when it is drawn, then the middle of its box is not the background: what is inside
/// the asset's own bytes is drawn; a data URL is resolved.
fn an_svg_may_hold_its_own_data() {
    let host = Asked::new();
    let href = format!("data:image/svg+xml;base64,{}", base64(SQUARE.as_bytes()));
    host.grant("inline", pointing_at(&href));
    let d = Drawn::new(
        r#"  <Image asset="inline" alt="Holds its own square" ratio="1/1" />"#,
        host,
    );
    let middle = d.at(WIDTH / 2., PAD + d.side() / 2.);
    assert_ne!(middle, d.background());
}

const TESTS: &[(&str, fn())] = &[
    ("an_svg_cannot_pull_in_a_file", an_svg_cannot_pull_in_a_file),
    ("an_svg_may_hold_its_own_data", an_svg_may_hold_its_own_data),
];

fn main() {
    image_support::run(TESTS);
}
