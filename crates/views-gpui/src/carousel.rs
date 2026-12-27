// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `Carousel`: its children as slides, one at a time or a few side by side, in the library's
//! carousel. Each child element (`For` and `If` expand in place) is a slide. The slide shown
//! is kept in the carousel's state entity per node instance, and in the bound value if there
//! is one.

use ui::{
    AnyElement, AppContext, Context, IntoElement, ParentElement, Styled, Window,
    component::carousel::{
        Carousel, CarouselContent, CarouselEvent, CarouselItem, CarouselNext, CarouselPagination,
        CarouselPaginationItem, CarouselPrevious, CarouselState,
    },
    div, relative,
};
use views_expr::Value;
use views_ir::NodeId;
use views_runtime::Frame;

use crate::{
    ViewPane,
    pane::{Held, Slot},
    parts::Part,
};

/// The most slides shown side by side.
const MAX_PER: f64 = 4.0;

impl ViewPane {
    pub(crate) fn carousel_el(
        &mut self,
        id: NodeId,
        frame: &Frame,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let slides = self.kids(id, frame, window, cx);
        let count = slides.len();
        let key = self.key(id, frame);
        let looping = self.flag(id, "loop", frame);
        // The library's carousel needs a slide; a view still streaming may have none yet.
        if count == 0 {
            return div().into_any_element();
        }
        let bound = self.bound_index(id, frame).map(|ix| ix.min(count - 1));
        if !self.held.contains_key(&key) {
            let state = cx.new(|_| {
                CarouselState::new(count)
                    .with_selected_index(bound.unwrap_or(0))
                    .with_looping(looping)
            });
            let f = frame.clone();
            let sub = cx.subscribe(&state, move |this, _, ev: &CarouselEvent, cx| {
                let CarouselEvent::Change(ix) = ev;
                let v = Value::Num(*ix as f64);
                if this.rt.has(id, "bind") && this.rt.eval(id, "bind", &f) != v {
                    let _ = this.rt.write_bind(id, &f, v.clone());
                }
                this.fire(id, "onChange", &f, v, cx);
                cx.notify();
            });
            self.held.insert(
                key.clone(),
                Held {
                    slot: Slot::Part(Part::Carousel(state)),
                    _subs: vec![sub],
                },
            );
        }
        let Some(Held {
            slot: Slot::Part(Part::Carousel(state)),
            ..
        }) = self.held.get(&key)
        else {
            return div().into_any_element();
        };
        let state = state.clone();
        // Slides come and go as the view streams or is edited; the bound index wins over
        // what the state holds when the two differ.
        state.update(cx, |s, cx| {
            s.set_item_count(count, cx);
            s.set_looping(looping, cx);
            if let Some(ix) = bound.filter(|ix| Some(*ix) != s.selected_index()) {
                s.set_selected_index(ix, cx);
            }
        });
        let shown = state.read(cx).selected_index().unwrap_or(0);
        let label = self.name(id, frame).unwrap_or_default();
        self.note(id, frame, &format!("{label}: {} of {count}", shown + 1));
        let per = self
            .num(id, "per", frame)
            .filter(|n| n.is_finite())
            .unwrap_or(1.0)
            .clamp(1.0, MAX_PER)
            .floor();
        let items = slides.into_iter().enumerate().map(|(ix, el)| {
            CarouselItem::new(self.eid_as(&format!("cs{ix}-"), id, frame), ix, &state)
                .flex_basis(relative((1.0 / per) as f32))
                .child(el)
        });
        let mut c = Carousel::new(self.eid(id, frame), &state)
            .accessibility_label(label)
            .w_full()
            // The previous and next buttons stand beside the slides, inside the pane.
            .px_12()
            .child(CarouselContent::new(&state).w_full().children(items))
            .child(CarouselPrevious::new(&state))
            .child(CarouselNext::new(&state));
        let dots = !matches!(self.rt.eval(id, "dots", frame), Value::Bool(false));
        if dots && count > 1 {
            c = c.child(CarouselPagination::new().children((0..count).map(|ix| {
                CarouselPaginationItem::new(self.eid_as(&format!("cd{ix}-"), id, frame), ix, &state)
            })));
        }
        c.into_any_element()
    }

    /// The bound index of a carousel or gallery, if it has a bound number that is one.
    pub(crate) fn bound_index(&self, id: NodeId, frame: &Frame) -> Option<usize> {
        if !self.rt.has(id, "bind") {
            return None;
        }
        self.rt
            .eval(id, "bind", frame)
            .as_num()
            .filter(|n| n.is_finite() && *n >= 0.0)
            .map(|n| n as usize)
    }
}
