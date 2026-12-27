// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `Quote`, `Figure`, `Empty` and `AvatarGroup`, and the status dot of an `Avatar`.

use ui::{
    AnyElement, Context, FontWeight, InteractiveElement, IntoElement, ParentElement, Role,
    StatefulInteractiveElement, Styled, TestSupportExt, Window,
    component::{
        Icon, Sizable,
        avatar::{Avatar, AvatarGroup},
        empty::{
            Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyMediaVariant,
            EmptyTitle,
        },
        h_flex, v_flex,
    },
    div,
};
use views_expr::Value;
use views_ir::{Node, NodeId};
use views_runtime::Frame;

use crate::{ViewPane, navs::field, style};

/// The tags drawn here.
pub(crate) const CONTENT_TAGS: &[&str] = &["Quote", "Figure", "Empty", "AvatarGroup"];

/// How many avatars a group shows before +N when `max` is left out.
const GROUP_MAX: usize = 4;

/// The most avatars a group draws, whatever `max` says.
const GROUP_MOST: usize = 50;

/// What a status is called when it names the person.
pub(crate) fn status_word(status: &str) -> Option<&'static str> {
    Some(match status {
        "online" => "online",
        "away" => "away",
        "busy" => "busy",
        "offline" => "offline",
        _ => return None,
    })
}

impl ViewPane {
    pub(crate) fn content_el(
        &mut self,
        n: &Node,
        frame: &Frame,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        match n.tag.as_str() {
            "Quote" => self.quote_el(n.id, frame, window, cx),
            "Figure" => self.figure_el(n.id, frame, window, cx),
            "Empty" => self.empty_el(n.id, frame, window, cx),
            _ => self.avatar_group_el(n.id, frame, cx),
        }
    }

    fn quote_el(
        &mut self,
        id: NodeId,
        frame: &Frame,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = style::tokens(cx);
        let kids = self.kids(id, frame, window, cx);
        let mut col = v_flex().flex_1().min_w_0().gap_2().children(kids);
        let cite = self.s(id, "cite", frame).filter(|c| !c.trim().is_empty());
        let mut e = div()
            .id(self.eid(id, frame))
            .test_support()
            .role(Role::Blockquote)
            .w_full()
            .border_color(theme.border);
        self.note(id, frame, cite.as_deref().unwrap_or_default());
        if let Some(c) = cite {
            let line = self.text_el(id, frame, 0, format!("\u{2014} {c}"), cx);
            col = col.child(
                div()
                    .text_sm()
                    .text_color(theme.muted_foreground)
                    .child(line),
            );
            e = e.aria_label(format!("Quote, {c}"));
        }
        // The bar is on the leading edge: the right when the view reads right to left.
        let e = if style::rtl() {
            e.border_r_2().pr_4()
        } else {
            e.border_l_2().pl_4()
        };
        e.child(col).into_any_element()
    }

    fn figure_el(
        &mut self,
        id: NodeId,
        frame: &Frame,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = style::tokens(cx);
        let kids = self.kids(id, frame, window, cx);
        let caption = self
            .s(id, "caption", frame)
            .filter(|c| !c.trim().is_empty());
        let label = self.s(id, "label", frame).filter(|c| !c.trim().is_empty());
        let mut e = v_flex()
            .id(self.eid(id, frame))
            .test_support()
            .role(Role::Figure)
            .w_full()
            .gap_2()
            .children(kids);
        let said = match (&label, &caption) {
            (Some(l), Some(c)) => Some(format!("{l}: {c}")),
            (Some(one), None) | (None, Some(one)) => Some(one.clone()),
            (None, None) => None,
        };
        self.note(id, frame, said.as_deref().unwrap_or_default());
        if let Some(said) = said {
            let mut line = h_flex()
                .w_full()
                .flex_wrap()
                .gap_1()
                .text_sm()
                .text_color(theme.muted_foreground);
            if let Some(l) = label {
                let l = self.text_el(id, frame, 1, l, cx);
                line = line.child(
                    div()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme.foreground)
                        .child(l),
                );
            }
            if let Some(c) = caption {
                let c = self.text_el(id, frame, 0, c, cx);
                line = line.child(div().min_w_0().child(c));
            }
            e = e.aria_label(said).child(line);
        }
        e.into_any_element()
    }

    fn empty_el(
        &mut self,
        id: NodeId,
        frame: &Frame,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let title = self.s(id, "title", frame).unwrap_or_default();
        let description = self
            .s(id, "description", frame)
            .filter(|d| !d.trim().is_empty());
        let icon = (self.s(id, "icon", frame).and_then(|n| style::icon(&n)))
            .or_else(|| style::icon("inbox"));
        let said = match &description {
            Some(d) => format!("{title}. {d}"),
            None => title.clone(),
        };
        self.note(id, frame, &said);
        let mut header = EmptyHeader::new()
            .title(EmptyTitle::new().child(self.text_el(id, frame, 0, title, cx)));
        if let Some(icon) = icon {
            header = header.media(
                EmptyMedia::new()
                    .with_variant(EmptyMediaVariant::Icon)
                    .child(Icon::new(icon)),
            );
        }
        if let Some(d) = description {
            header = header
                .description(EmptyDescription::new().child(self.text_el(id, frame, 1, d, cx)));
        }
        let kids = self.kids(id, frame, window, cx);
        let mut e = Empty::new().header(header);
        if !kids.is_empty() {
            e = e.content(EmptyContent::new().children(kids));
        }
        div()
            .id(self.eid(id, frame))
            .test_support()
            .role(Role::Status)
            .aria_label(said)
            .w_full()
            .child(e)
            .into_any_element()
    }

    /// What a `Table`, `List`, `For` or `Chart` with nothing to show draws by itself: the
    /// library's empty state with `icon` and `title`, a status named by the title. The text
    /// is not selectable: it is the view's, not the data's.
    pub(crate) fn auto_empty(
        &mut self,
        id: NodeId,
        frame: &Frame,
        title: String,
        icon: &str,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = style::tokens(cx);
        let mut header = EmptyHeader::new().title(EmptyTitle::new().child(title.clone()));
        if let Some(icon) = style::icon(icon) {
            header = header.media(
                EmptyMedia::new()
                    .with_variant(EmptyMediaVariant::Icon)
                    .child(Icon::new(icon).text_color(theme.muted_foreground)),
            );
        }
        div()
            .id(self.eid_as("empty", id, frame))
            .test_support()
            .role(Role::Status)
            .aria_label(title)
            .w_full()
            .child(Empty::new().header(header))
            .into_any_element()
    }

    fn avatar_group_el(&mut self, id: NodeId, frame: &Frame, cx: &mut Context<Self>) -> AnyElement {
        let theme = style::tokens(cx);
        let items = self.listed(id, "items", frame);
        let max = (self.num(id, "max", frame))
            .filter(|m| m.is_finite())
            .map_or(GROUP_MAX, |m| m.max(1.0) as usize)
            .min(GROUP_MOST);
        let shown: Vec<&Value> = items.iter().take(max).collect();
        let more = items.len() - shown.len();
        let names: Vec<String> = (shown.iter())
            .map(|i| match i {
                Value::Str(s) => s.to_string(),
                _ => field(i, "name"),
            })
            .collect();
        let assets: Vec<String> = shown.iter().map(|i| i.field("asset").to_text()).collect();
        let found = self.rt.text_images(id, &frame.inst, &assets);
        let size = self.s(id, "size", frame);
        let sized = |a: Avatar| match size.as_deref() {
            Some("sm") => a.small(),
            Some("lg") => a.large(),
            _ => a,
        };
        let avatars: Vec<Avatar> = (names.iter().zip(found))
            .map(|(name, pic)| {
                let mut a = Avatar::new().name(name.clone());
                if let Some(pic) = pic.and_then(|p| self.picture_of(p)) {
                    a = a.src(pic);
                }
                sized(a)
            })
            .collect();
        // A person with no name is drawn as a blank avatar and left out of the name.
        let named: Vec<&str> = (names.iter().map(|n| n.trim()))
            .filter(|n| !n.is_empty())
            .collect();
        let mut said = named.join(", ");
        if more > 0 {
            said = format!("{said} and {more} more");
        }
        self.note(id, frame, &said);
        let group = AvatarGroup::new().limit(max).children(avatars);
        let group = match size.as_deref() {
            Some("sm") => group.small(),
            Some("lg") => group.large(),
            _ => group,
        };
        let mut row = h_flex()
            .id(self.eid(id, frame))
            .test_support()
            .role(Role::Group)
            .aria_label(said)
            .items_center()
            .gap_1()
            .child(group);
        if more > 0 {
            row = row.child(
                div()
                    .text_sm()
                    .text_color(theme.muted_foreground)
                    .child(format!("+{more}")),
            );
        }
        row.into_any_element()
    }

    /// An avatar with its status dot at the bottom trailing corner, in the status's tone.
    pub(crate) fn with_status(
        &mut self,
        id: NodeId,
        frame: &Frame,
        avatar: AnyElement,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(word) = self.s(id, "status", frame).as_deref().and_then(status_word) else {
            return avatar;
        };
        let theme = style::tokens(cx);
        let tone = match word {
            "online" => style::tone(&theme, "success"),
            "away" => style::tone(&theme, "warning"),
            "busy" => style::tone(&theme, "danger"),
            _ => style::tone(&theme, "muted"),
        };
        let name = self.s(id, "name", frame).unwrap_or_default();
        let dot = div()
            .absolute()
            .bottom_0()
            .size(style::status_dot())
            .rounded_full()
            .border_2()
            .border_color(theme.background)
            .bg(tone);
        let dot = if style::rtl() {
            dot.left_0()
        } else {
            dot.right_0()
        };
        div()
            .id(self.eid_as("status", id, frame))
            .test_support()
            .role(Role::Image)
            .aria_label(format!("{name}, {word}"))
            .relative()
            .flex_none()
            .child(avatar)
            .child(dot)
            .into_any_element()
    }
}
