// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Offscreen rendering for screenshots and timings. Needs a GPU or a software Vulkan driver.

use std::{rc::Rc, sync::Arc, time::Instant};

use ui::{
    AppContext, Bounds, HeadlessAppContext, WindowBounds, WindowOptions, assets::AllAssets, point,
    px, size, test::TestWindowExt,
};
use views_ir::Limits;
use views_runtime::{Host, MemoryStore};

use crate::ViewPane;

mod host_path;
pub use host_path::{HostPath, Steps, host_path};

/// A rendered view.
pub struct Shot {
    pub image: image::RgbaImage,
    /// Time to build the pane and draw the first frame.
    pub first_frame_us: u128,
    /// Time to draw a second frame with no changes.
    pub warm_frame_us: u128,
    pub truncated: bool,
    /// Element building in the first and second frame (no layout or paint).
    pub build_us: (u64, u64),
}

pub fn context() -> HeadlessAppContext {
    let mut cx = HeadlessAppContext::with_platform(
        ui::platform::current_platform(true).text_system(),
        Arc::new(AllAssets),
        ui::platform::current_headless_renderer,
    );
    cx.update(ui::init);
    cx
}

/// The font families the theme draws with that the text system does not have. A shot made
/// without one falls back on another font and moves every glyph, so a run stops instead.
pub fn missing_fonts(cx: &mut HeadlessAppContext) -> Vec<String> {
    cx.update(|cx| {
        let t = crate::style::tokens(cx);
        let have = cx.text_system().all_font_names();
        [t.font_family, t.mono_font_family]
            .into_iter()
            .map(|f| f.to_string())
            .filter(|f| !have.iter().any(|h| h == f))
            .collect()
    })
}

/// Render `source` at `width` logical pixels wide in light or dark, then crop to content.
pub fn render(
    cx: &mut HeadlessAppContext,
    source: &str,
    dark: bool,
    width: f32,
    host: Rc<dyn Host>,
) -> Result<Shot, String> {
    render_after(cx, source, dark, width, host, None, None)
}

/// A pointer drag from one window point to another: `[x0, y0, x1, y1]`.
pub type Drag = [f32; 4];

/// As [`render`], after an optional pointer drag: how a shot shows selected text, or what a
/// press opened. With a `height` the window is that tall and the shot is not cropped, which
/// suits a dialog over the window.
pub fn render_after(
    cx: &mut HeadlessAppContext,
    source: &str,
    dark: bool,
    width: f32,
    host: Rc<dyn Host>,
    drag: Option<Drag>,
    height: Option<f32>,
) -> Result<Shot, String> {
    cx.update(|cx| {
        // Every shot shows end states: nothing that moves (what a press opens, a value that
        // changed after the first frame, a spinner) is caught half way.
        cx.set_reduce_motion(true);
        crate::style::set_appearance(
            if dark {
                crate::style::Appearance::Dark
            } else {
                crate::style::Appearance::Light
            },
            cx,
        )
    });
    let fixed = height.is_some();
    let height = height.unwrap_or(1600.0);
    let src = source.to_string();
    let start = Instant::now();
    let (handle, pane) = cx
        .update(|cx| {
            ui::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds {
                        origin: Default::default(),
                        size: size(px(width), px(height)),
                    })),
                    focus: false,
                    show: false,
                    ..Default::default()
                },
                cx,
                |_, cx| {
                    cx.new(|_| {
                        let mut pane = ViewPane::with_host(
                            &src,
                            host,
                            MemoryStore::handle(),
                            Limits::default(),
                        );
                        pane.set_slot_content(Box::new(crate::fixtures::SampleSlots));
                        pane
                    })
                },
            )
        })
        .map_err(|e| e.to_string())?;
    cx.update_window(handle, |_, window, cx| window.render_frame(cx))
        .map_err(|e| e.to_string())?;
    let first_frame_us = start.elapsed().as_micros();
    let first_build = cx.update(|cx| pane.read(cx).build_us());
    // Pictures decode off the frame; let that finish and draw them before the capture.
    cx.run_until_parked();
    cx.update_window(handle, |_, window, cx| window.render_frame(cx))
        .map_err(|e| e.to_string())?;
    cx.run_until_parked();
    if let Some([x0, y0, x1, y1]) = drag {
        cx.update_window(handle, |_, window, cx| {
            window.drag(point(px(x0), px(y0)), point(px(x1), px(y1)), cx)
        })
        .map_err(|e| e.to_string())?;
        // What the press asked the window for (a dialog, a notification) opens after the frame.
        for _ in 0..3 {
            cx.run_until_parked();
            cx.update_window(handle, |_, window, cx| window.render_frame(cx))
                .map_err(|e| e.to_string())?;
        }
    }
    let t = Instant::now();
    cx.update_window(handle, |_, window, cx| {
        window.refresh();
        window.render_frame(cx)
    })
    .map_err(|e| e.to_string())?;
    let warm_frame_us = t.elapsed().as_micros();
    let truncated = cx.update(|cx| pane.read(cx).truncated());
    let second_build = cx.update(|cx| pane.read(cx).build_us());
    let image = cx.capture_screenshot(handle).map_err(|e| e.to_string())?;
    let _ = cx.update_window(handle, |_, window, _| window.remove_window());
    Ok(Shot {
        image: if fixed { image } else { crop(image) },
        first_frame_us,
        warm_frame_us,
        truncated,
        build_us: (first_build, second_build),
    })
}

/// Draw `source` once, then `frames` more frames, calling `change` with the runtime and the
/// frame's number before each: how a view keeps up while its state changes. The time of
/// each of those frames, in microseconds, in order. Light theme, a window `width` wide.
pub fn changing_frames(
    cx: &mut HeadlessAppContext,
    source: &str,
    width: f32,
    host: Rc<dyn Host>,
    frames: usize,
    change: &dyn Fn(&views_runtime::Runtime, usize),
) -> Result<Vec<u128>, String> {
    cx.update(|cx| crate::style::set_appearance(crate::style::Appearance::Light, cx));
    let src = source.to_string();
    let (handle, pane) = cx
        .update(|cx| {
            ui::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds {
                        origin: Default::default(),
                        size: size(px(width), px(1600.0)),
                    })),
                    focus: false,
                    show: false,
                    ..Default::default()
                },
                cx,
                |_, cx| {
                    cx.new(|_| {
                        ViewPane::with_host(&src, host, MemoryStore::handle(), Limits::default())
                    })
                },
            )
        })
        .map_err(|e| e.to_string())?;
    cx.update_window(handle, |_, window, cx| window.render_frame(cx))
        .map_err(|e| e.to_string())?;
    cx.run_until_parked();
    let mut out = Vec::with_capacity(frames);
    for i in 0..frames {
        let t = Instant::now();
        cx.update(|cx| change(pane.read(cx).runtime(), i));
        cx.update_window(handle, |_, window, cx| {
            window.refresh();
            window.render_frame(cx)
        })
        .map_err(|e| e.to_string())?;
        out.push(t.elapsed().as_micros());
    }
    let _ = cx.update_window(handle, |_, window, _| window.remove_window());
    Ok(out)
}

/// Trim trailing rows that are plain background, keeping a margin.
fn crop(img: image::RgbaImage) -> image::RgbaImage {
    let (w, h) = img.dimensions();
    if w == 0 || h == 0 {
        return img;
    }
    let bg = *img.get_pixel(w - 1, h - 1);
    let mut last = 0;
    for y in (0..h).rev() {
        if (0..w).any(|x| img.get_pixel(x, y) != &bg) {
            last = y;
            break;
        }
    }
    let keep = (last + 32).min(h);
    image::imageops::crop_imm(&img, 0, 0, w, keep).to_image()
}
