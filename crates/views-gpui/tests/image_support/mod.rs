// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Helpers for the picture tests: a headless pane, a host that counts what it is asked for,
//! the height of what lies between two buttons, and image bytes made in the test.
//!
//! Pictures draw no element a test can find, so a view under test puts a `Button` before and
//! after each `Image` and reads the picture's box from the buttons' places. The first two
//! buttons, `g0` and `g1`, give the gap of the column.

#![allow(dead_code)]

use std::{cell::RefCell, collections::BTreeMap, rc::Rc, sync::Arc};

use ui::{
    AnyWindowHandle, AppContext, Bounds, Entity, HeadlessAppContext, Modifiers, MouseButton,
    MouseDownEvent, MouseUpEvent, Pixels, PlatformInput, Point, WindowBounds, WindowOptions,
    assets::AllAssets,
    px, size,
    test::{TestQueryExt, TestWindowExt},
};
use views_gpui::ViewPane;
use views_ir::{Limits, NodeId};
use views_runtime::{FixtureHost, Host, HostError, MemoryStore};

/// The fixture host's pictures, plus names granted in the test, with every request recorded.
pub struct Asked {
    inner: FixtureHost,
    extra: RefCell<BTreeMap<String, Arc<[u8]>>>,
    names: RefCell<Vec<String>>,
}

impl Asked {
    pub fn new() -> Rc<Asked> {
        Rc::new(Asked {
            inner: views_gpui::fixtures::host(),
            extra: RefCell::default(),
            names: RefCell::default(),
        })
    }

    pub fn grant(&self, name: &str, bytes: Vec<u8>) {
        self.extra
            .borrow_mut()
            .insert(name.to_string(), Arc::from(bytes));
    }

    pub fn asked(&self) -> Vec<String> {
        self.names.borrow().clone()
    }

    pub fn times(&self, name: &str) -> usize {
        self.names.borrow().iter().filter(|n| *n == name).count()
    }
}

impl Host for Asked {
    fn image(&self, asset: &str) -> Result<Arc<[u8]>, HostError> {
        self.names.borrow_mut().push(asset.to_string());
        if let Some(b) = self.extra.borrow().get(asset) {
            return Ok(b.clone());
        }
        self.inner.image(asset)
    }
}

pub struct Shown {
    pub cx: HeadlessAppContext,
    pub h: AnyWindowHandle,
    pub pane: Entity<ViewPane>,
}

impl Shown {
    /// The view in a window `width` wide, after its first frame and before any picture has
    /// decoded.
    pub fn first_frame(src: &str, host: Rc<dyn Host>, width: f32) -> Shown {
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
                            size: size(px(width), px(1600.)),
                        })),
                        focus: false,
                        show: false,
                        ..Default::default()
                    },
                    cx,
                    |_, cx| {
                        cx.new(|_| {
                            ViewPane::with_host(
                                &src,
                                host,
                                MemoryStore::handle(),
                                Limits::default(),
                            )
                        })
                    },
                )
            })
            .expect("window");
        let mut s = Shown { cx, h, pane };
        s.frame();
        s
    }

    /// The view after its pictures have decoded and been drawn.
    pub fn open(src: &str, host: Rc<dyn Host>, width: f32) -> Shown {
        let mut s = Shown::first_frame(src, host, width);
        s.settle();
        s
    }

    pub fn frame(&mut self) {
        self.cx
            .update_window(self.h, |_, window, cx| window.render_frame(cx))
            .expect("frame");
    }

    pub fn settle(&mut self) {
        for _ in 0..3 {
            self.cx.run_until_parked();
            self.frame();
        }
    }

    /// Where the button labelled `label` is.
    pub fn button(&mut self, label: &str) -> Bounds<Pixels> {
        self.cx
            .update_window(self.h, |_, window, _| window.find_by_label(label).bounds())
            .expect("window")
    }

    /// The column's gap, from the buttons `g0` and `g1`.
    pub fn gap(&mut self) -> f32 {
        let (a, b) = (self.button("g0"), self.button("g1"));
        f32::from(b.origin.y - a.bottom())
    }

    /// The width of the column's content.
    pub fn width(&mut self) -> f32 {
        f32::from(self.button("g0").size.width)
    }

    /// The height of what lies between the buttons `above` and `below`.
    pub fn between(&mut self, above: &str, below: &str) -> f32 {
        let gap = self.gap();
        let (a, b) = (self.button(above), self.button(below));
        f32::from(b.origin.y - a.bottom()) - 2.0 * gap
    }

    /// A point inside what lies between the buttons `above` and `below`.
    pub fn inside(&mut self, above: &str, below: &str) -> Point<Pixels> {
        let (a, b) = (self.button(above), self.button(below));
        Point {
            x: a.origin.x + px(8.),
            y: a.bottom() + (b.origin.y - a.bottom()) / 2.0,
        }
    }

    pub fn press_at(&mut self, at: Point<Pixels>) {
        for input in [
            PlatformInput::MouseDown(MouseDownEvent {
                button: MouseButton::Left,
                position: at,
                modifiers: Modifiers::default(),
                click_count: 1,
                first_mouse: false,
            }),
            PlatformInput::MouseUp(MouseUpEvent {
                button: MouseButton::Left,
                position: at,
                modifiers: Modifiers::default(),
                click_count: 1,
            }),
        ] {
            self.cx
                .update_window(self.h, |_, window, cx| {
                    window.dispatch_event(input, cx);
                })
                .expect("event");
            self.settle();
        }
    }

    pub fn press_button(&mut self, label: &str) {
        let at = self.button(label).center();
        self.press_at(at);
    }

    pub fn key(&mut self, key: &str) {
        self.cx
            .update_window(self.h, |_, window, cx| window.press(key, cx))
            .expect("key");
        self.settle();
    }

    pub fn nodes(&mut self, tag: &str) -> Vec<NodeId> {
        let pane = self.pane.clone();
        self.cx.update(|cx| {
            let doc = pane.read(cx).runtime().doc();
            doc.preorder()
                .into_iter()
                .filter(|id| doc.nodes[id].is(tag))
                .collect()
        })
    }

    /// What the pane recorded for each `Image`: `image: <alt>` or `no image: <alt>`.
    pub fn notes(&mut self) -> Vec<String> {
        let ids = self.nodes("Image");
        let pane = self.pane.clone();
        self.cx.update(|cx| {
            let p = pane.read(cx);
            ids.iter()
                .map(|id| p.shown(*id).unwrap_or_default().to_string())
                .collect()
        })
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

    pub fn frames(&mut self) -> u64 {
        let pane = self.pane.clone();
        self.cx.update(|cx| pane.read(cx).frames())
    }

    pub fn open_dialogs(&mut self) -> usize {
        let pane = self.pane.clone();
        self.cx.update(|cx| pane.read(cx).open_dialogs())
    }

    /// Labels of the elements with `role` in the last frame.
    pub fn labels(&mut self, role: ui::Role) -> Vec<String> {
        self.cx
            .update_window(self.h, |_, window, _| {
                window
                    .find_all_by_role(role)
                    .iter()
                    .map(|e| e.label().unwrap_or_default().to_string())
                    .collect()
            })
            .expect("window")
    }
}

/// `src` with the two gap buttons first.
pub fn view(body: &str) -> String {
    format!(
        "<View version=\"0.1\" local={{{{ i: 0 }}}}>\n  <Button class=\"w-full\">g0</Button>\n  <Button class=\"w-full\">g1</Button>\n{body}\n</View>"
    )
}

/// The default pane width of the view tests.
pub const WIDTH: f32 = 720.;

/// Two lengths in pixels are the same within a pixel.
pub fn near(a: f32, b: f32) -> bool {
    (a - b).abs() <= 1.0
}

/// The smallest whole GIF: one pixel, then the trailer.
pub const GIF: &[u8] = b"GIF89a\x01\x00\x01\x00\x80\x00\x00\x00\x00\x00\xff\xff\xff!\xf9\x04\x01\x00\x00\x00\x00,\x00\x00\x00\x00\x01\x00\x01\x00\x00\x02\x02D\x01\x00;";

/// Bytes that start as each format starts, with junk after the start. The GIFs are whole
/// pictures with the junk after their trailer; a GIF cut short is refused before decoding.
pub fn starts() -> Vec<(&'static str, Vec<u8>)> {
    let junk = [0u8; 40];
    let with = |head: &[u8]| [head, &junk[..]].concat();
    let gif87 = [b"GIF87a", &GIF[6..]].concat();
    vec![
        ("png", with(b"\x89PNG\r\n\x1a\n")),
        ("jpeg", with(b"\xff\xd8\xff\xe0")),
        ("gif87", with(&gif87)),
        ("gif89", with(GIF)),
        ("webp", with(b"RIFF\x24\0\0\0WEBPVP8 ")),
        ("bmp", with(b"BM")),
    ]
}

/// The checksum PNG chunks carry.
fn crc32(bytes: &[u8]) -> u32 {
    let mut c = 0xffff_ffffu32;
    for b in bytes {
        c ^= *b as u32;
        for _ in 0..8 {
            c = if c & 1 == 1 {
                0xedb8_8320 ^ (c >> 1)
            } else {
                c >> 1
            };
        }
    }
    !c
}

/// The start of a PNG that says it is `w` by `h` pixels, with no pixel data after it.
pub fn png_header(w: u32, h: u32) -> Vec<u8> {
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut chunk = b"IHDR".to_vec();
    chunk.extend(w.to_be_bytes());
    chunk.extend(h.to_be_bytes());
    chunk.extend([8, 6, 0, 0, 0]);
    out.extend(13u32.to_be_bytes());
    out.extend(&chunk);
    out.extend(crc32(&chunk).to_be_bytes());
    out
}

/// A small deterministic generator, so property tests need no dependency.
pub struct Lcg(pub u64);

impl Lcg {
    pub fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        self.0 >> 33
    }

    pub fn bytes(&mut self, n: usize) -> Vec<u8> {
        (0..n).map(|_| self.next() as u8).collect()
    }
}

/// Runs the named tests on the main thread, as the other view test files do.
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
