// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Display components.

use ui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, TestSupportExt, Window,
    component::{
        Icon, Sizable, avatar::Avatar, h_flex, skeleton::Skeleton, spinner::Spinner, tag::Tag,
        v_flex,
    },
    div, px,
};
use views_expr::Value;
use views_ir::Node;
use views_runtime::Frame;

use crate::{ViewPane, kbd, style};

/// The library's tag in a tone: what a `Badge` is drawn with.
pub(crate) fn tone_tag(tone: Option<&str>) -> Tag {
    match tone {
        Some("info") => Tag::info(),
        Some("success") => Tag::success(),
        Some("warning") => Tag::warning(),
        Some("danger") => Tag::danger(),
        Some("accent") => Tag::primary(),
        _ => Tag::secondary(),
    }
}

impl ViewPane {
    pub(crate) fn display(
        &mut self,
        n: &Node,
        frame: &Frame,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let id = n.id;
        let theme = style::tokens(cx);
        let tone = self.tone_word(id, "tone", frame);
        match n.tag.as_str() {
            "Badge" => {
                let (t, label) = self.label_text(id, frame, cx);
                self.note(id, frame, &t);
                let tag = tone_tag(tone.as_deref());
                // In a row narrower than its text the badge shrinks, keeps to one line and
                // ends in an ellipsis; its name stays the whole text.
                let text = div().min_w_0().truncate();
                let text = match label {
                    Some(styled) => text.child(styled),
                    None => text.child(t),
                };
                tag.small()
                    .flex_shrink(1.)
                    .min_w_0()
                    .overflow_hidden()
                    .child(text)
                    .into_any_element()
            }
            "Kbd" => {
                let t = self.rt.text(id, frame);
                self.note(id, frame, &t);
                // Key caps drawn from theme tokens; each key of a keystroke gets its own cap,
                // and the keystrokes of a sequence stand a little further apart. The whole
                // shortcut is one element, named in words.
                let strokes = kbd::strokes(&t);
                let spoken = kbd::spoken(&strokes);
                h_flex()
                    .id(self.eid(id, frame))
                    .test_support()
                    .role(ui::Role::Label)
                    .aria_label(spoken)
                    .gap_2()
                    .children(strokes.into_iter().map(|keys| {
                        h_flex().gap_1().children(keys.into_iter().map(|k| {
                            div()
                                .px_1p5()
                                .min_w(style::key_cap_width())
                                .text_center()
                                .rounded(theme.radius * 0.5)
                                .border_1()
                                .border_color(theme.border)
                                .bg(theme.secondary)
                                .text_xs()
                                .font_family(theme.mono_font_family.clone())
                                .child(kbd::cap(&k))
                        }))
                    }))
                    .into_any_element()
            }
            "Stat" => self.stat(id, frame, window, cx),
            "Table" => self.table(id, frame, window, cx),
            "Timeline" => self.timeline_el(id, frame, cx),
            "Calendar" => self.calendar_el(id, frame, cx),
            "Board" => self.board_el(id, frame, window, cx),
            "List" => {
                let items = self.rt.eval(id, "items", frame);
                let items = items.as_list().unwrap_or(&[]);
                let ordered = self.flag(id, "ordered", frame);
                if items.is_empty() {
                    let empty = self
                        .s(id, "empty", frame)
                        .unwrap_or_else(|| "Nothing here yet.".into());
                    return div()
                        .text_sm()
                        .text_color(theme.muted_foreground)
                        .child(empty)
                        .into_any_element();
                }
                let max = self.rt.limits().max_list;
                // Children draw each item's title line with the item in scope.
                let frames = match self.written(id) {
                    true => self.rt.list_frames(id, frame),
                    false => vec![],
                };
                let mut list = v_flex().w_full();
                // Numbers sit right-aligned in a gutter as wide as the widest, in digits of
                // one width, so every title starts at one place.
                let count = items.len().min(max);
                let gutter = ordered.then(|| style::text_width(&format!("{count}."), window));
                for (i, it) in items.iter().take(max).enumerate() {
                    let (title, desc, badge, icon) = match it {
                        Value::Map(_) => (
                            it.field("title").to_text(),
                            it.field("description").to_text(),
                            it.field("badge").to_text(),
                            style::icon(&it.field("icon").to_text()),
                        ),
                        other => (other.to_text(), String::new(), String::new(), None),
                    };
                    // An icon takes the bullet's place; a numbered item keeps its number and
                    // shows the icon after it. A name outside the icon list leaves the marker.
                    let mut mark = h_flex()
                        .min_h(window.line_height())
                        .gap_1p5()
                        .items_center()
                        .text_color(theme.muted_foreground);
                    if let Some(w) = gutter {
                        mark = mark.child(
                            div()
                                .min_w(w)
                                .text_right()
                                .font_features(style::tabular())
                                .child(format!("{}.", i + 1)),
                        );
                    }
                    match icon {
                        Some(icon) => {
                            mark = mark
                                .child(Icon::new(icon).size_4().text_color(theme.muted_foreground));
                        }
                        None if !ordered => mark = mark.child("•"),
                        None => {}
                    }
                    // `min_w_0` lets a long title wrap within the row instead of widening it.
                    let mut body = v_flex().flex_1().min_w_0().gap_0p5();
                    match frames.get(i) {
                        Some(f) => body = body.child(self.inline(id, f, cx).1),
                        // A record with a description and no title shows the description
                        // alone.
                        _ if !title.is_empty() || desc.is_empty() => {
                            body = body.child(self.text_el(id, frame, 2 * i, title, cx));
                        }
                        _ => {}
                    }
                    if !desc.is_empty() {
                        body = body.child(
                            div()
                                .text_sm()
                                .text_color(theme.muted_foreground)
                                .child(self.text_el(id, frame, 2 * i + 1, desc, cx)),
                        );
                    }
                    let mut row = h_flex()
                        .gap_3()
                        .py_2()
                        .border_b_1()
                        .border_color(theme.border)
                        .items_start()
                        .child(mark)
                        .child(body);
                    if !badge.is_empty() {
                        row = row.child(Tag::secondary().small().child(badge));
                    }
                    list = list.child(row);
                }
                if items.len() > max {
                    list = list.child(div().pt_2().child(self.cut_note(
                        id,
                        frame,
                        items.len(),
                        cx,
                    )));
                }
                list.into_any_element()
            }
            "Progress" => self.progress(id, frame, cx),
            "ProgressRing" => self.ring(id, frame, window, cx),
            // A chart's hover box is placed by the window; a contained pane shows none, and the
            // wheel still scrolls past it.
            "Chart" if self.contained() => div()
                .relative()
                .child(self.chart(id, frame, cx))
                .child(
                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_full()
                        .block_mouse_except_scroll(),
                )
                .into_any_element(),
            "Chart" => self.chart(id, frame, cx),
            "Drawing" => self.drawing_el(id, frame, window, cx),
            "Diagram" => self.diagram_el(id, frame, window, cx),
            "Math" => self.math_el(id, frame, window, cx),
            "Icon" => self.icon_el(id, frame, cx),
            "Avatar" => {
                let name = self.s(id, "name", frame).unwrap_or_default();
                let mut a = Avatar::new().name(name);
                if let Some(pic) = self.picture(id, "asset", frame) {
                    a = a.src(pic);
                }
                let a = match self.s(id, "size", frame).as_deref() {
                    Some("sm") => a.small(),
                    Some("lg") => a.large(),
                    _ => a,
                }
                .into_any_element();
                self.with_status(id, frame, a, cx)
            }
            "Image" => self.image_el(id, frame, cx),
            "Carousel" => self.carousel_el(id, frame, window, cx),
            "Gallery" => self.gallery_el(id, frame, cx),
            "Split" => self.split_el(id, frame, window, cx),
            "Callout" => self.callout(id, frame, cx),
            "Tooltip" => {
                let kids = self.kids(id, frame, window, cx);
                self.tooltip_el(id, frame, kids, window, cx)
            }
            "Skeleton" => {
                if let Some(h) = self.s(id, "height", frame) {
                    return Skeleton::new()
                        .w_full()
                        .h(px(views_catalog::size_px(&h)))
                        .rounded(theme.radius)
                        .into_any_element();
                }
                let lines = self.num(id, "lines", frame).unwrap_or(3.0).clamp(1.0, 12.0) as usize;
                v_flex()
                    .w_full()
                    .gap_2()
                    .children((0..lines).map(|i| {
                        Skeleton::new()
                            .h(style::skeleton_line())
                            .w(if i + 1 == lines && lines > 1 {
                                ui::relative(0.6)
                            } else {
                                ui::relative(1.)
                            })
                            .rounded(theme.radius)
                    }))
                    .into_any_element()
            }
            "Spinner" => {
                let s = Spinner::new();
                let s = match self.s(id, "size", frame).as_deref() {
                    Some("sm") => s.small(),
                    Some("lg") => s.large(),
                    _ => s,
                };
                let mut e = h_flex().gap_2().child(s);
                if let Some(l) = self.s(id, "label", frame) {
                    e = e.child(div().text_sm().text_color(theme.muted_foreground).child(l));
                }
                e.into_any_element()
            }
            tag if crate::navs::NAV_TAGS.contains(&tag) => self.nav(n, frame, window, cx),
            tag if crate::content::CONTENT_TAGS.contains(&tag) => {
                self.content_el(n, frame, window, cx)
            }
            "Fact" => self.fact(id, frame, window, cx),
            tag if crate::agent::AGENT_TAGS.contains(&tag)
                && self.rt.host().tier() == views_runtime::Tier::Conversation =>
            {
                self.agent(n, frame, cx)
            }
            // Outside a conversation there is no one to send a follow-up to.
            "FollowUps" => div().into_any_element(),
            other => {
                // Unknown tag: a visible placeholder, never a blank view.
                let kids = self.kids(id, frame, window, cx);
                v_flex()
                    .gap_1()
                    .p_2()
                    .border_1()
                    .border_dashed()
                    .border_color(theme.border)
                    .rounded(theme.radius)
                    .child(
                        div()
                            .text_xs()
                            .text_color(theme.muted_foreground)
                            .child(format!("<{other}> is not available")),
                    )
                    .children(kids)
                    .into_any_element()
            }
        }
    }
}
