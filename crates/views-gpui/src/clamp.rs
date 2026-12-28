// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Text cut after a number of lines, and the link under it that shows the rest.

use std::rc::Rc;

use ui::{
    AnyElement, Context, Div, ElementId, IntoElement, ParentElement, Styled,
    component::{link::Link, v_flex},
    div,
};
use views_ir::NodeId;
use views_runtime::Frame;

use crate::{ViewPane, style};

/// What a text asks for: how many lines, and whether the reader may open it.
pub(crate) struct Clamp {
    lines: Option<usize>,
    expandable: bool,
    open: bool,
}

impl ViewPane {
    /// Read a node's `lines` and `expandable` before its text is built. An expandable text
    /// that is closed has its text element report whether it was cut.
    pub(crate) fn clamp(&mut self, id: NodeId, frame: &Frame, cx: &mut Context<Self>) -> Clamp {
        let lines = self
            .num(id, "lines", frame)
            .and_then(views_catalog::clamp_lines)
            // Inside `truncate` the text keeps to one line, so it is cut where that line ends
            // and the ellipsis stays in view.
            .map(|n| if self.one_line { 1 } else { n });
        let expandable = lines.is_some() && self.flag(id, "expandable", frame);
        let key = self.key(id, frame);
        let open = expandable && self.expanded.contains(&key);
        if expandable && !open {
            let pane = cx.weak_entity();
            self.watch_cut = Some(Rc::new(move |cut, cx| {
                let _ = pane.update(cx, |this, cx| {
                    let changed = if cut {
                        this.cut.insert(key.clone())
                    } else {
                        this.cut.remove(&key)
                    };
                    if changed {
                        cx.notify();
                    }
                });
            }));
        }
        Clamp {
            lines,
            expandable,
            open,
        }
    }

    /// A `Text` or `Heading` with no text (no children, only spaces, only expressions that
    /// give nothing): no box, no line and no gap, so what follows sits where it would if the
    /// node were absent. The node keeps its ID; it shows again when its text comes.
    pub(crate) fn empty_text(&mut self) -> AnyElement {
        self.watch_cut = None;
        div().hidden().into_any_element()
    }

    /// Clamp the text box `e` and, when the text is cut or open, put the link under it.
    pub(crate) fn clamped(
        &mut self,
        id: NodeId,
        frame: &Frame,
        clamp: Clamp,
        mut e: Div,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        // Text without inline tags or content never asked for the report.
        self.watch_cut = None;
        if let Some(n) = clamp.lines.filter(|_| !clamp.open) {
            e = style::clamp(e, n);
        }
        let key = self.key(id, frame);
        if !clamp.expandable || !(clamp.open || self.cut.contains(&key)) {
            return e.into_any_element();
        }
        let words = if clamp.open {
            self.s(id, "less", frame)
                .unwrap_or_else(|| crate::reader::word("show_less").into())
        } else {
            self.s(id, "more", frame)
                .unwrap_or_else(|| crate::reader::word("show_more").into())
        };
        let ElementId::Name(base) = self.eid(id, frame) else {
            unreachable!("eid is a name")
        };
        let toggle = Link::new(ElementId::Name(format!("{base}-more").into()))
            .child(words)
            .on_click(cx.listener(move |this, _, _, cx| {
                if !this.expanded.remove(&key) {
                    this.expanded.insert(key.clone());
                }
                cx.notify();
            }));
        v_flex()
            .w_full()
            .gap_1()
            .items_start()
            .child(e.w_full())
            .child(toggle)
            .into_any_element()
    }
}
