// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `scrollTo(key)` and `focus(key)` bring an element into sight: once a frame has laid the
//! element out, each scroll area around it, from the innermost out to the pane, moves the
//! least that shows it, its top first when it is taller than the area. An element the frame
//! did not draw (in a closed tab, a hidden branch) moves nothing.

use ui::{
    AnyElement, Bounds, Context, IntoElement, ParentElement, Pixels, ScrollHandle, Styled, canvas,
    div, point, px,
};
use views_ir::NodeId;

use crate::ViewPane;

/// How far the area must move down (negative: the content up) to show `b` within `view`.
fn needed(b: &Bounds<Pixels>, view: &Bounds<Pixels>) -> f32 {
    let (top, bottom) = (f32::from(b.top()), f32::from(b.bottom()));
    let (vtop, vbottom) = (f32::from(view.top()), f32::from(view.bottom()));
    if top < vtop || bottom - top > vbottom - vtop {
        vtop - top
    } else if bottom > vbottom {
        vbottom - bottom
    } else {
        0.
    }
}

/// Move `h` by `dy` within its ends; how far it moved.
fn shift(h: &ScrollHandle, dy: f32) -> f32 {
    let (off, max) = (h.offset(), h.max_offset());
    let y = (f32::from(off.y) + dy).clamp(-f32::from(max.y), 0.);
    h.set_offset(point(off.x, px(y)));
    y - f32::from(off.y)
}

impl ViewPane {
    /// `el`, the element `id`; when it is the one to bring into sight, it is watched for its
    /// bounds, and after this frame the areas around it move.
    pub(crate) fn revealed(
        &mut self,
        id: NodeId,
        el: AnyElement,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        if self.stops.reveal != Some(id) {
            return el;
        }
        let pane = cx.entity().downgrade();
        div()
            .relative()
            .child(el)
            .child(
                canvas(
                    move |b, window, cx| {
                        let pane = pane.clone();
                        window.defer(cx, move |_, cx| {
                            let _ = pane.update(cx, |p, cx| p.reveal_at(id, b, cx));
                        });
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
            )
            .into_any_element()
    }

    /// Move the areas around `id`, drawn at `b`, innermost first, so it shows.
    fn reveal_at(&mut self, id: NodeId, mut b: Bounds<Pixels>, cx: &mut Context<Self>) {
        if self.stops.reveal.take() != Some(id) {
            return;
        }
        let doc = self.rt.doc();
        let mut handles: Vec<ScrollHandle> = (doc.ancestors(id))
            .filter_map(|a| {
                (self.stops.areas.iter())
                    .find(|(n, _)| *n == a.id)
                    .map(|(_, h)| h.clone())
            })
            .collect();
        handles.push(self.stops.root.clone());
        let mut moved = false;
        for h in handles {
            let dy = needed(&b, &h.bounds());
            if dy.abs() < 0.5 {
                continue;
            }
            let by = shift(&h, dy);
            b.origin.y += px(by);
            moved |= by.abs() >= 0.5;
        }
        if moved {
            cx.notify();
        }
    }
}

impl ViewPane {
    /// Where the pane and each scroll area stand, for tests: the pane's offset first.
    #[doc(hidden)]
    pub fn scroll_offsets(&self) -> Vec<f32> {
        std::iter::once(&self.stops.root)
            .chain(self.stops.areas.iter().map(|(_, h)| h))
            .map(|h| f32::from(h.offset().y))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ui::size;

    fn at(y: f32, h: f32) -> Bounds<Pixels> {
        Bounds::new(point(px(0.), px(y)), size(px(h), px(h)))
    }

    #[test]
    fn an_element_in_sight_needs_no_move() {
        assert_eq!(needed(&at(20., 10.), &at(0., 100.)), 0.);
    }

    #[test]
    fn below_the_area_moves_the_content_up_by_the_least() {
        assert_eq!(needed(&at(150., 10.), &at(0., 100.)), -60.);
    }

    #[test]
    fn above_the_area_or_taller_than_it_shows_its_top() {
        assert_eq!(needed(&at(-30., 10.), &at(0., 100.)), 30.);
        assert_eq!(needed(&at(50., 300.), &at(0., 100.)), -50.);
    }
}
