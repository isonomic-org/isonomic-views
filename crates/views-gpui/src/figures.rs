// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Numbers drawn: a `Stat` with its change and a sparkline under it, a `Progress` bar that
//! moves while its value is unknown, a `ProgressRing` with content in its middle, and the
//! count under a list cut at the list limit.

use ui::{
    AnyElement, Context, FontWeight, InteractiveElement, IntoElement, ParentElement, Styled,
    TestSupportExt, Window,
    component::{
        Icon, Sizable, h_flex,
        progress::{Progress, ProgressCircle},
        v_flex,
    },
    div,
};
use views_ir::NodeId;
use views_runtime::{Frame, Trend, progress_value, ring_value, stat_delta_in, stat_text_in};

use crate::{ViewPane, style};

/// The place of the cut line's text among its node's texts: past any a table draws.
const CUT_TEXT: usize = u16::MAX as usize;

impl ViewPane {
    pub(crate) fn stat(
        &mut self,
        id: NodeId,
        frame: &Frame,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = style::tokens(cx);
        let tone = self.tone_word(id, "tone", frame);
        // A `Label` takes the place of `label`, with its style tags.
        let label = match self.part(id, "Label") {
            Some(l) => {
                let (text, el) = self.inline_as(l, frame, false, cx);
                self.note(l, frame, &text);
                el
            }
            None => {
                let label = self.s(id, "label", frame).unwrap_or_default();
                self.text_el(id, frame, 0, label, cx)
            }
        };
        let value = stat_text_in(&self.rt.eval(id, "value", frame), &self.rt.locale());
        // A value whose expression failed says so, rather than looking merely empty.
        let failed = self.rt.failed(id, "value");
        self.note(id, frame, &value);
        let mut e = v_flex()
            .gap_1()
            .min_w_0()
            .child(
                div()
                    .text_sm()
                    .text_color(theme.muted_foreground)
                    .child(label),
            )
            .child(
                // A number is never broken over two lines: too narrow, it ends in an ellipsis.
                div()
                    .truncate()
                    .font_features(style::tabular())
                    .text_2xl()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(
                        tone.as_deref()
                            .map_or(theme.foreground, |t| style::tone(&theme, t)),
                    )
                    .child(self.text_el(id, frame, 1, value, cx)),
            );
        let delta = stat_delta_in(
            &self.rt.eval(id, "delta", frame),
            self.s(id, "deltaFormat", frame).as_deref(),
            self.s(id, "deltaTone", frame).as_deref(),
            &self.rt.locale(),
        );
        if let Some(d) = delta {
            let color = d
                .tone
                .as_deref()
                .map_or(theme.muted_foreground, |t| style::tone(&theme, t));
            let mut row = h_flex().gap_1().items_center().text_sm().text_color(color);
            if let Some(icon) = style::trend_icon(d.trend == Trend::Up, d.trend == Trend::Down) {
                row = row.child(Icon::new(icon).xsmall().text_color(color));
            }
            e = e.child(row.child(d.text));
        }
        if failed {
            let note = self.text_el(id, frame, 2, "Could not be worked out", cx);
            e = e.child(
                div()
                    .id(self.stat_failed_id(id, frame))
                    .test_support()
                    .text_xs()
                    .text_color(theme.danger)
                    .child(note),
            );
        }
        if let Some(c) = self.s(id, "caption", frame) {
            e = e.child(div().text_xs().text_color(theme.muted_foreground).child(c));
        }
        // A sparkline inside draws last, under the numbers.
        e.children(self.kids(id, frame, window, cx))
            .into_any_element()
    }

    /// The line under a list that shows only its first `max_list` of `all` items.
    pub(crate) fn cut_note(
        &mut self,
        id: NodeId,
        frame: &Frame,
        all: usize,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let shown = self.rt.limits().max_list;
        let loc = self.rt.locale();
        let text = (self.rt.words().get("list.cut"))
            .replace("{shown}", &loc.number(shown as f64, 0))
            .replace("{all}", &loc.number(all as f64, 0));
        self.note(id, frame, &text);
        self.cut_line(id, frame, text, cx)
    }

    /// A muted line under what `id` draws only part of, such as a chart of its first records.
    pub(crate) fn cut_line(
        &mut self,
        id: NodeId,
        frame: &Frame,
        text: String,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = style::tokens(cx);
        div()
            .text_sm()
            .text_color(theme.muted_foreground)
            .child(self.text_el(id, frame, CUT_TEXT, text, cx))
            .into_any_element()
    }

    /// The element of the line that says a `Stat`'s value could not be worked out. For tests.
    #[doc(hidden)]
    pub fn stat_failed_id(&self, id: NodeId, frame: &Frame) -> ui::ElementId {
        self.eid_as("failed", id, frame)
    }

    pub(crate) fn progress(
        &mut self,
        id: NodeId,
        frame: &Frame,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = style::tokens(cx);
        let v = progress_value(&self.rt.eval(id, "value", frame));
        // A value still unknown notes no number.
        self.note(id, frame, &v.map(views_expr::fmt_num).unwrap_or_default());
        let label = self.s(id, "label", frame);
        let mut p = Progress::new(self.eid(id, frame))
            .value(v.unwrap_or(0.0) as f32)
            .loading(v.is_none());
        if let Some(l) = &label {
            p = p.accessibility_label(l.clone());
        }
        if let Some(t) = self.tone_word(id, "tone", frame) {
            p = p.color(style::tone(&theme, &t));
        }
        let mut e = v_flex().w_full().gap_1p5();
        if let Some(l) = label {
            let shown = views_runtime::progress_text(v);
            e = e.child(
                h_flex().justify_between().text_sm().child(l).child(
                    div()
                        .font_features(style::tabular())
                        .text_color(theme.muted_foreground)
                        .child(shown),
                ),
            );
        }
        e.child(p).into_any_element()
    }

    pub(crate) fn ring(
        &mut self,
        id: NodeId,
        frame: &Frame,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = style::tokens(cx);
        let v = ring_value(&self.rt.eval(id, "value", frame));
        self.note(id, frame, &views_expr::fmt_num(v));
        let side = style::ring_size(self.s(id, "size", frame).as_deref().unwrap_or("md"));
        let kids = self.kids(id, frame, window, cx);
        let mut c = ProgressCircle::new(self.eid(id, frame))
            .value(v as f32)
            .size(side)
            .flex_none()
            .text_sm()
            .children(kids);
        if let Some(l) = self.s(id, "label", frame) {
            c = c.accessibility_label(l);
        }
        if let Some(t) = self.tone_word(id, "tone", frame) {
            c = c.color(style::tone(&theme, &t));
        }
        c.into_any_element()
    }
}
