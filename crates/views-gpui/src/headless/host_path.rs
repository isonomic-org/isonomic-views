// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The path a host runs, timed: a view streamed into a pane in a window a chunk at a time with
//! a frame after each (`ViewPane::append`, then build, layout and paint), and the frames of a
//! slider drag, each a new value from the slider followed by a frame.

use std::{rc::Rc, time::Instant};

use ui::{
    AppContext, Bounds, HeadlessAppContext, WindowBounds, WindowOptions,
    component::slider::{SliderEvent, SliderValue},
    px, size,
    test::TestWindowExt,
};
use views_ir::Limits;
use views_runtime::{Host, MemoryStore};

use crate::ViewPane;

/// The window the view is streamed into, in logical pixels: as wide as the report's shots.
const WINDOW: (f32, f32) = (1200.0, 1600.0);

/// Microseconds: in all and the worst single step.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Steps {
    pub count: usize,
    pub total_us: u128,
    pub worst_us: u128,
}

impl Steps {
    fn add(&mut self, us: u128) {
        self.count += 1;
        self.total_us += us;
        self.worst_us = self.worst_us.max(us);
    }
}

/// What the host path cost.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HostPath {
    /// One step a chunk: `ViewPane::append` and the frame after it.
    pub stream: Steps,
    /// One step a slider value: the change and the frame after it. Nothing when the view has
    /// no slider.
    pub drag: Steps,
    /// The source the pane holds once streamed, to compare with what was sent.
    pub source: String,
    /// The last frame of the stream was cut by its budget.
    pub truncated: bool,
}

/// Stream `source` into a pane `chunk` bytes at a time (at character boundaries) with a frame
/// after each, then drag its first `Slider` through `drag_steps` values with a frame after
/// each.
pub fn host_path(
    cx: &mut HeadlessAppContext,
    source: &str,
    chunk: usize,
    drag_steps: usize,
    host: Rc<dyn Host>,
) -> Result<HostPath, String> {
    let (handle, pane) = cx
        .update(|cx| {
            ui::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds {
                        origin: Default::default(),
                        size: size(px(WINDOW.0), px(WINDOW.1)),
                    })),
                    focus: false,
                    show: false,
                    ..Default::default()
                },
                cx,
                |_, cx| {
                    cx.new(|_| {
                        ViewPane::with_host("", host, MemoryStore::handle(), Limits::default())
                    })
                },
            )
        })
        .map_err(|e| e.to_string())?;
    let frame = |cx: &mut HeadlessAppContext| {
        cx.update_window(handle, |_, window, cx| window.render_frame(cx))
            .map_err(|e| e.to_string())
    };
    frame(cx)?;
    let mut out = HostPath::default();
    let mut at = 0;
    while at < source.len() {
        let mut end = (at + chunk.max(1)).min(source.len());
        while !source.is_char_boundary(end) {
            end += 1;
        }
        let piece = &source[at..end];
        let t = Instant::now();
        cx.update(|cx| pane.update(cx, |p, cx| p.append(piece, cx)));
        frame(cx)?;
        out.stream.add(t.elapsed().as_micros());
        at = end;
    }
    out.truncated = cx.update(|cx| pane.read(cx).truncated());
    out.source = cx.update(|cx| pane.read(cx).source().to_string());
    let slider = cx.update(|cx| {
        let p = pane.read(cx);
        p.find("Slider").and_then(|id| p.slider(id))
    });
    if let Some(slider) = slider {
        for i in 0..drag_steps {
            let v = (i % 101) as f32;
            let s = slider.clone();
            let t = Instant::now();
            cx.update_window(handle, |_, window, cx| {
                s.update(cx, |st, cx| {
                    st.set_value(v, window, cx);
                    cx.emit(SliderEvent::Change(SliderValue::Single(v)));
                });
            })
            .map_err(|e| e.to_string())?;
            frame(cx)?;
            out.drag.add(t.elapsed().as_micros());
        }
    }
    let _ = cx.update_window(handle, |_, window, _| window.remove_window());
    Ok(out)
}
