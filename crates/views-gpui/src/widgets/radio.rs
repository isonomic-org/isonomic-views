// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `RadioGroup`: one choice among a few options, each on its own line.

use ui::{
    AnyElement, Context, IntoElement, ParentElement, Styled,
    component::radio::{Radio, RadioGroup},
    div,
};
use views_ir::NodeId;
use views_runtime::Frame;

use super::options;
use crate::ViewPane;

/// At most this many options are drawn; a longer list belongs in a `Select`.
pub const MAX_RADIOS: usize = 24;

impl ViewPane {
    pub(super) fn radio_el(
        &mut self,
        id: NodeId,
        frame: &Frame,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let list = self.rt.eval(id, "options", frame);
        let (labels, values) = options(&list);
        let cur = self.rt.eval(id, "bind", frame);
        // Nothing is chosen while the value names no option.
        let chosen = values
            .iter()
            .take(MAX_RADIOS)
            .position(|v| *v == cur || (!cur.is_null() && v.to_text() == cur.to_text()));
        let shown = chosen.map(|i| labels[i].clone()).unwrap_or_default();
        self.note(id, frame, &shown);
        let muted = crate::style::tokens(cx).muted_foreground;
        let radios = labels
            .into_iter()
            .take(MAX_RADIOS)
            .enumerate()
            .map(|(i, label)| {
                let mut r = Radio::new(self.eid_as(&format!("r{i}-"), id, frame)).label(label);
                let help = list
                    .as_list()
                    .and_then(|l| l.get(i))
                    .map(|o| o.field("description"))
                    .filter(|d| !d.is_null())
                    .map(|d| d.to_text());
                if let Some(help) = help.filter(|h| !h.trim().is_empty()) {
                    r = r.child(div().text_sm().text_color(muted).child(help));
                }
                r
            });
        let f = frame.clone();
        let group = if self.s(id, "direction", frame).as_deref() == Some("row") {
            RadioGroup::horizontal(self.eid_as("g", id, frame))
        } else {
            RadioGroup::vertical(self.eid_as("g", id, frame))
        };
        group
            .selected_index(chosen)
            .disabled(self.flag(id, "disabled", frame))
            .children(radios)
            .on_change(cx.listener(move |this, ix: &usize, _, cx| this.choose(id, &f, *ix, cx)))
            .into_any_element()
    }

    /// Choose option `ix` of the radio group `id`, as a press on it does.
    pub fn choose(&mut self, id: NodeId, frame: &Frame, ix: usize, cx: &mut Context<Self>) {
        let (_, values) = options(&self.rt.eval(id, "options", frame));
        let Some(v) = values.get(ix).filter(|_| ix < MAX_RADIOS).cloned() else {
            return;
        };
        if self.flag(id, "disabled", frame) {
            return;
        }
        if self.rt.eval(id, "bind", frame) != v {
            let _ = self.rt.write_bind(id, frame, v.clone());
            self.fire(id, "onChange", frame, v, cx);
        } else {
            cx.notify();
        }
    }
}
