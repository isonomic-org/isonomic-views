// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Shared helpers for `slot_media.rs`: slot content that records what the pane hands it
//! and where it is drawn, and a headless window around a pane.

use std::{
    cell::RefCell,
    collections::{HashMap, HashSet},
    rc::Rc,
    sync::Arc,
};

use ui::{
    AnyElement, AnyWindowHandle, App, AppContext, Bounds, Entity, FocusHandle, HeadlessAppContext,
    InteractiveElement, IntoElement, Styled, Window, WindowBounds, WindowOptions,
    assets::AllAssets, canvas, div, px, size, test::TestWindowExt,
};
use views_gpui::{SlotContent, SlotRequest, ViewPane};
use views_ir::{Limits, NodeId};
use views_runtime::{FixtureHost, Host, MemoryStore};

/// What the test host's slot content saw and drew.
#[derive(Default)]
pub struct Seen {
    /// Names whose content is ready; the others return None (a skeleton).
    pub ready: HashSet<String>,
    /// Every request the pane handed over, in order.
    pub calls: Vec<SlotRequest>,
    /// The top edge and the width of the `probe` slot's content in the last paint.
    pub probe: Option<(f32, f32)>,
    /// One focus handle per slot name whose content takes focus.
    pub focus: HashMap<String, FocusHandle>,
}

/// Slot content for these tests. `probe` draws a thin box and records where it is; names
/// that start with `focus` draw a box that takes focus; `tall` draws a box as high as the
/// `sm` token; anything else in `ready` draws an empty box.
#[derive(Clone, Default)]
pub struct Probe(Rc<RefCell<Seen>>);

impl SlotContent for Probe {
    fn element(&mut self, req: &SlotRequest, _: &mut Window, cx: &mut App) -> Option<AnyElement> {
        let mut seen = self.0.borrow_mut();
        seen.calls.push(req.clone());
        if req.name == "probe" {
            let state = self.0.clone();
            return Some(
                canvas(
                    move |b, _, _| {
                        state.borrow_mut().probe =
                            Some((f32::from(b.origin.y), f32::from(b.size.width)));
                    },
                    |_, _, _, _| {},
                )
                .w_full()
                .h_1()
                .into_any_element(),
            );
        }
        if !seen.ready.contains(&req.name) {
            return None;
        }
        if req.name.starts_with("focus") {
            let h = seen
                .focus
                .entry(req.name.clone())
                .or_insert_with(|| cx.focus_handle().tab_stop(true))
                .clone();
            return Some(div().track_focus(&h).w_full().h_4().into_any_element());
        }
        let h = if req.name == "tall" {
            views_catalog::size_px("sm")
        } else {
            0.
        };
        Some(div().w_full().h(px(h)).into_any_element())
    }
}

pub struct Shown {
    pub cx: HeadlessAppContext,
    pub h: AnyWindowHandle,
    pub pane: Entity<ViewPane>,
    pub seen: Rc<RefCell<Seen>>,
}

impl Shown {
    pub fn new(src: &str, host: Rc<dyn Host>, ready: &[&str]) -> Self {
        let mut cx = HeadlessAppContext::with_platform(
            ui::platform::current_platform(true).text_system(),
            Arc::new(AllAssets),
            ui::platform::current_headless_renderer,
        );
        cx.update(ui::init);
        let probe = Probe::default();
        probe
            .0
            .borrow_mut()
            .ready
            .extend(ready.iter().map(|s| s.to_string()));
        let seen = probe.0.clone();
        let mut pane = ViewPane::with_host(src, host, MemoryStore::handle(), Limits::default());
        pane.set_slot_content(Box::new(probe));
        let (h, pane) = cx
            .update(|cx| {
                cx.set_reduce_motion(true);
                ui::open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(Bounds {
                            origin: Default::default(),
                            size: size(px(720.), px(1200.)),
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
        let mut s = Self { cx, h, pane, seen };
        s.frame();
        s
    }

    pub fn granting(src: &str, names: &[&str], ready: &[&str]) -> Self {
        let mut host = FixtureHost::default();
        for n in names {
            host = host.with_slot(n);
        }
        Self::new(src, Rc::new(host), ready)
    }

    pub fn frame(&mut self) {
        self.cx
            .update_window(self.h, |_, window, cx| window.render_frame(cx))
            .expect("frame");
    }

    pub fn probe(&self) -> (f32, f32) {
        self.seen.borrow().probe.expect("the probe was painted")
    }

    pub fn shown_slots(&mut self) -> Vec<SlotRequest> {
        let pane = self.pane.clone();
        self.cx.update(|cx| pane.read(cx).slots_shown().to_vec())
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

    pub fn shown(&mut self, id: NodeId) -> String {
        let pane = self.pane.clone();
        self.cx
            .update(|cx| pane.read(cx).shown(id).unwrap_or_default().to_string())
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

    pub fn focused(&mut self, name: &str) -> bool {
        let h = self.seen.borrow().focus.get(name).cloned().expect("handle");
        self.cx
            .update_window(self.h, |_, window, _| h.is_focused(window))
            .expect("window")
    }
}
