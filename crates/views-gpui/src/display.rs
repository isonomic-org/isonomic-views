// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Display components.

use ui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, Window,
    component::{
        Icon, Sizable,
        alert::{Alert, AlertVariant},
        avatar::Avatar,
        h_flex,
        skeleton::Skeleton,
        spinner::Spinner,
        tag::Tag,
        tooltip::Tooltip,
        v_flex,
    },
    div, px,
};
use views_expr::Value;
use views_ir::Node;
use views_runtime::Frame;

use crate::{ViewPane, style};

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
        let tone = self.s(id, "tone", frame);
        match n.tag.as_str() {
            "Badge" => {
                let t = self.rt.text(id, frame);
                self.note(id, frame, &t);
                let tag = match tone.as_deref() {
                    Some("info") => Tag::info(),
                    Some("success") => Tag::success(),
                    Some("warning") => Tag::warning(),
                    Some("danger") => Tag::danger(),
                    Some("accent") => Tag::primary(),
                    _ => Tag::secondary(),
                };
                tag.small().child(t).into_any_element()
            }
            "Kbd" => {
                let t = self.rt.text(id, frame);
                self.note(id, frame, &t);
                // Key caps drawn from theme tokens; each key of a chord gets its own cap.
                h_flex()
                    .gap_1()
                    .children(t.split(['-', '+']).filter(|k| !k.is_empty()).map(|k| {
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
                            .child(key_label(k))
                    }))
                    .into_any_element()
            }
            "Stat" => self.stat(id, frame, window, cx),
            "Table" => self.table(id, frame, window, cx),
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
                let mut list = v_flex().w_full();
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
                    if ordered {
                        mark = mark.child(format!("{}.", i + 1));
                    }
                    match icon {
                        Some(icon) => {
                            mark = mark
                                .child(Icon::new(icon).size_4().text_color(theme.muted_foreground));
                        }
                        None if !ordered => mark = mark.child("•"),
                        None => {}
                    }
                    let mut body = v_flex().flex_1().gap_0p5();
                    // A record with a description and no title shows the description alone.
                    if !title.is_empty() || desc.is_empty() {
                        body = body.child(self.text_el(id, frame, 2 * i, title, cx));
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
            "Icon" => {
                let name = self
                    .s(id, "name", frame)
                    .and_then(|n| style::icon(&n))
                    .unwrap_or_else(style::fallback_icon);
                let color = self
                    .s(id, "color", frame)
                    .map(|c| style::palette(&theme, &c))
                    .or(tone.as_deref().map(|t| style::tone(&theme, t)))
                    .unwrap_or(theme.foreground);
                let icon = Icon::new(name).text_color(color);
                match self.s(id, "size", frame).as_deref() {
                    Some("sm") => icon.size_3p5(),
                    Some("lg") => icon.size_7(),
                    _ => icon.size_4(),
                }
                .into_any_element()
            }
            "Avatar" => {
                let name = self.s(id, "name", frame).unwrap_or_default();
                let mut a = Avatar::new().name(name);
                if let Some(pic) = self.picture(id, "asset", frame) {
                    a = a.src(pic);
                }
                match self.s(id, "size", frame).as_deref() {
                    Some("sm") => a.small(),
                    Some("lg") => a.large(),
                    _ => a,
                }
                .into_any_element()
            }
            "Image" => self.image_el(id, frame, cx),
            "Callout" => {
                let t = self.rt.text(id, frame);
                self.note(id, frame, &t);
                let variant = match tone.as_deref() {
                    Some("success") => AlertVariant::Success,
                    Some("warning") => AlertVariant::Warning,
                    Some("danger") => AlertVariant::Error,
                    Some("info") => AlertVariant::Info,
                    _ => AlertVariant::Default,
                };
                let tone = tone.as_deref().unwrap_or("neutral");
                let icon = self
                    .s(id, "icon", frame)
                    .and_then(|n| style::icon(&n))
                    .unwrap_or_else(|| style::callout_icon(tone));
                let mut a = Alert::new(self.eid(id, frame), t)
                    .with_variant(variant)
                    .icon(Icon::new(icon));
                if tone == "accent" {
                    let (fg, bg, rule) = style::callout_accent(&theme);
                    a = a.text_color(fg).bg(bg).border_color(rule);
                }
                if let Some(title) = self.s(id, "title", frame) {
                    a = a.title(title);
                }
                a.into_any_element()
            }
            "Tooltip" => {
                // An empty or blank text shows no tooltip at all, not an empty box.
                let text = self.s(id, "text", frame).filter(|t| !t.trim().is_empty());
                let kids = self.kids(id, frame, window, cx);
                if self.contained() {
                    return self.contained_tooltip(id, frame, kids, cx);
                }
                let e = h_flex().id(self.eid(id, frame)).children(kids);
                match text.map(SharedString::from) {
                    Some(text) => e
                        .tooltip(move |window, cx| Tooltip::new(text.clone()).build(window, cx))
                        .into_any_element(),
                    None => e.into_any_element(),
                }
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

fn key_label(k: &str) -> String {
    match k.to_ascii_lowercase().as_str() {
        "cmd" | "command" => "⌘".into(),
        "shift" => "⇧".into(),
        "alt" | "option" => "⌥".into(),
        "ctrl" | "control" => "⌃".into(),
        "enter" | "return" => "↵".into(),
        "escape" | "esc" => "esc".into(),
        other if other.len() == 1 => other.to_uppercase(),
        other => other.to_string(),
    }
}
