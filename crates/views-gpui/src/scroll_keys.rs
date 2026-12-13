// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! How a `ScrollArea` that scrolls down answers the keys and hands the wheel on: Page Up and
//! Page Down move it by most of its height, Home and End to its ends, while the focus is
//! inside it and no field takes the typing. The wheel over an area that can still move
//! moves only that area; at its end the wheel goes on to the area or pane around it, and so
//! do the keys.

use ui::{
    App, Context, Div, InteractiveElement, KeyDownEvent, ParentElement, ScrollEvent, ScrollHandle,
    Stateful, StatefulInteractiveElement, Window, point, px,
};

use crate::ViewPane;

/// The share of the area's height a Page key moves, so a line of the last page stays in
/// sight.
const PAGE: f32 = 0.9;

/// The area's scroll handle, kept across frames by its element ID.
pub(crate) fn handle(area: &ui::ElementId, window: &mut Window, cx: &mut App) -> ScrollHandle {
    let key = ui::ElementId::NamedChild(std::sync::Arc::new(area.clone()), "scroll".into());
    window
        .use_keyed_state(key, cx, |_, _| ScrollHandle::new())
        .read(cx)
        .clone()
}

/// Move the area down by `dy` (negative moves the content up), within its ends. Whether it
/// moved.
fn shift(h: &ScrollHandle, to: impl FnOnce(f32, f32) -> f32) -> bool {
    let (off, max) = (h.offset(), h.max_offset());
    let y = to(f32::from(off.y), f32::from(max.y)).clamp(-f32::from(max.y), 0.);
    if (y - f32::from(off.y)).abs() < 0.5 {
        return false;
    }
    h.set_offset(point(off.x, px(y)));
    true
}

/// The new offset for a key, given the offset and the farthest offset, or `None` for a key
/// that does not scroll.
fn key_offset(key: &str, page: f32) -> Option<impl FnOnce(f32, f32) -> f32> {
    let step: fn(f32, f32, f32) -> f32 = match key {
        "pagedown" => |y, _, page| y - page,
        "pageup" => |y, _, page| y + page,
        "home" => |_, _, _| 0.,
        "end" => |_, max, _| -max,
        _ => return None,
    };
    Some(move |y, max| step(y, max, page))
}

/// `area` with the handle and the keys, holding `content`, which takes the wheel first: it
/// moves the area while the area can move that way, and stops the wheel there; at the end
/// it lets the wheel go on to the area (which cannot move) and the one around it.
pub(crate) fn chained(
    area: Stateful<Div>,
    content: Div,
    h: ScrollHandle,
    cx: &mut Context<ViewPane>,
) -> Stateful<Div> {
    let (keys, wheel) = (h.clone(), h.clone());
    let content = content.on_scroll(cx.listener(move |_, ev: &ScrollEvent, window, cx| {
        let dy = f32::from(ev.delta.pixel_delta(window.line_height()).y);
        if dy != 0. && shift(&wheel, |y, _| y + dy) {
            cx.stop_propagation();
            cx.notify();
        }
    }));
    area.track_scroll(&h)
        .on_key_down(cx.listener(move |this, ev: &KeyDownEvent, window, cx| {
            let k = &ev.keystroke;
            if k.modifiers.modified() || this.typing_has_focus(window, cx) {
                return;
            }
            let page = f32::from(keys.bounds().size.height) * PAGE;
            if let Some(to) = key_offset(&k.key, page)
                && shift(&keys, to)
            {
                cx.stop_propagation();
                cx.notify();
            }
        }))
        .child(content)
}
