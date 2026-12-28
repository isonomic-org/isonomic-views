// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `Gallery`: pictures the host provides, in the library's grid of even tiles. Pressing a tile
//! opens the picture over the pane, whole, with previous, next and close; the arrow keys move
//! and Escape closes. The open picture is in the bound value if there is one, else in the
//! gallery's state; the viewer is opened and closed through the pane's list of open dialogs.

use std::sync::Arc;

use ui::{
    AnyElement, AppContext, Context, Entity, Image, InteractiveElement, IntoElement, KeyDownEvent,
    MouseButton, ObjectFit, ParentElement, Role, StatefulInteractiveElement, Styled, StyledImage,
    TestSupportExt,
    component::{
        Disableable, FocusTrapElement, Icon, Sizable,
        button::{Button, ButtonVariants},
        h_flex,
        image_grid::{ImageGrid, ImageGridItem},
        v_flex,
    },
    div, img,
};
use views_expr::Value;
use views_ir::NodeId;
use views_runtime::Frame;

use crate::{
    ViewPane,
    pane::{Held, Slot},
    parts::Part,
    style,
};

/// The most columns of tiles.
const MAX_COLUMNS: f64 = 6.0;
/// Tiles shown before the last says how many more there are, by default.
const MAX_TILES: f64 = 24.0;

/// The picture open in a gallery's viewer, when nothing is bound to it.
#[derive(Default)]
pub(crate) struct GalleryState {
    open: Option<usize>,
}

/// One picture of a gallery: its picture, if the host gave one, what it shows, and its caption.
struct Shot {
    pic: Option<Arc<Image>>,
    alt: String,
    caption: Option<String>,
}

impl ViewPane {
    fn shots(&mut self, id: NodeId, frame: &Frame) -> Vec<Shot> {
        let items = self.rt.eval(id, "items", frame);
        let items = items.as_list().unwrap_or(&[]).to_vec();
        let names: Vec<String> = items.iter().map(|i| i.field("asset").to_text()).collect();
        let found = self.rt.text_images(id, &frame.inst, &names);
        items
            .iter()
            .zip(found)
            .map(|(i, f)| Shot {
                pic: f.and_then(|f| self.picture_of(f)),
                alt: i.field("alt").to_text(),
                caption: Some(i.field("caption").to_text()).filter(|c| !c.is_empty()),
            })
            .collect()
    }

    fn gallery_state(
        &mut self,
        id: NodeId,
        frame: &Frame,
        cx: &mut Context<Self>,
    ) -> Entity<GalleryState> {
        let key = self.key(id, frame);
        if let Some(Held {
            slot: Slot::Part(Part::Gallery(s)),
            ..
        }) = self.held.get(&key)
        {
            return s.clone();
        }
        let s = cx.new(|_| GalleryState::default());
        self.held.insert(
            key,
            Held {
                slot: Slot::Part(Part::Gallery(s.clone())),
                _subs: vec![],
            },
        );
        s
    }

    /// The picture open in the gallery's viewer, if any.
    fn gallery_open(&mut self, id: NodeId, frame: &Frame, cx: &mut Context<Self>) -> Option<usize> {
        if self.rt.has(id, "bind") {
            return self.bound_index(id, frame);
        }
        self.gallery_state(id, frame, cx).read(cx).open
    }

    /// Open the picture `ix` in the viewer, or close it.
    fn gallery_set(
        &mut self,
        id: NodeId,
        frame: &Frame,
        ix: Option<usize>,
        cx: &mut Context<Self>,
    ) {
        if self.rt.has(id, "bind") {
            let v = ix.map_or(Value::Null, |i| Value::Num(i as f64));
            let _ = self.rt.write_bind(id, frame, v);
        }
        self.gallery_state(id, frame, cx)
            .update(cx, |s, _| s.open = ix);
        cx.notify();
    }

    pub(crate) fn gallery_shut(&mut self, id: NodeId, frame: &Frame, cx: &mut Context<Self>) {
        self.gallery_set(id, frame, None, cx);
    }

    pub(crate) fn gallery_el(
        &mut self,
        id: NodeId,
        frame: &Frame,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let shots = self.shots(id, frame);
        let label = self.name(id, frame).unwrap_or_default();
        self.note(id, frame, &format!("{label}: {} pictures", shots.len()));
        // Inside a dialog or a sheet the tiles do not open: one overlay at a time.
        if !self.in_dialog
            && let Some(ix) = self.gallery_open(id, frame, cx)
            && ix < shots.len()
        {
            self.dialogs_wanted.push((id, frame.clone()));
        }
        let t = style::tokens(cx);
        let tiles = shots.into_iter().map(|s| match s.pic {
            Some(pic) => ImageGridItem::image(pic, s.alt),
            None => ImageGridItem::element(
                div()
                    .size_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .p_2()
                    .bg(t.muted)
                    .text_xs()
                    .text_color(t.muted_foreground)
                    .child(s.alt.clone()),
                s.alt,
            ),
        });
        let columns = self
            .num(id, "columns", frame)
            .filter(|n| n.is_finite())
            .unwrap_or(3.0)
            .clamp(1.0, MAX_COLUMNS) as u16;
        let ratio = self
            .s(id, "ratio", frame)
            .as_deref()
            .and_then(crate::image::ratio)
            .unwrap_or(1.0);
        let max = self
            .num(id, "max", frame)
            .filter(|n| n.is_finite())
            .unwrap_or(MAX_TILES)
            .max(1.0) as usize;
        let mut grid = ImageGrid::new(self.eid(id, frame))
            .items(tiles)
            .columns(columns)
            .ratio(ratio)
            .max_visible(max);
        if !label.is_empty() {
            grid = grid.accessibility_label(label);
        }
        let f = frame.clone();
        grid.on_click(
            cx.listener(move |this, ix: &usize, _, cx| this.gallery_set(id, &f, Some(*ix), cx)),
        )
        .w_full()
        .into_any_element()
    }

    /// The open picture of a gallery over the pane: a dialog named by the picture's alt, with
    /// previous, next and close. None when no picture of it is open.
    pub(crate) fn gallery_viewer(
        &mut self,
        id: NodeId,
        frame: &Frame,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let shots = self.shots(id, frame);
        let ix = self
            .gallery_open(id, frame, cx)?
            .min(shots.len().checked_sub(1)?);
        let count = shots.len();
        let shot = &shots[ix];
        let t = style::tokens(cx);
        let focus = self.popup_focus(&self.key(id, frame), cx);
        let (prev, next) = style::step_icons();
        let step = move |this: &mut ViewPane, by: isize, f: &Frame, cx: &mut Context<ViewPane>| {
            let to = (ix as isize + by).clamp(0, count as isize - 1) as usize;
            if to != ix {
                this.gallery_set(id, f, Some(to), cx);
            }
        };
        let close = move |this: &mut ViewPane,
                          window: &mut ui::Window,
                          cx: &mut Context<ViewPane>,
                          f: &Frame| {
            let back = crate::dialog::closed(this, id, &f.inst, cx);
            cx.notify();
            this.dialog_focus_back(back, window, cx);
        };
        let picture = match &shot.pic {
            Some(pic) => img(pic.clone())
                .size_full()
                .object_fit(ObjectFit::Contain)
                .into_any_element(),
            None => div()
                .text_color(t.muted_foreground)
                .child(shot.alt.clone())
                .into_any_element(),
        };
        let (f1, f2, f3, f4) = (frame.clone(), frame.clone(), frame.clone(), frame.clone());
        let button = |name: &str, icon, label: &str, off: bool| {
            Button::new(self.eid_as(name, id, frame))
                .ghost()
                .icon(Icon::new(icon))
                .accessibility_label(label.to_string())
                .tooltip(label.to_string())
                .disabled(off)
        };
        let head = h_flex()
            .w_full()
            .justify_between()
            .gap_2()
            .child(
                div()
                    .text_sm()
                    .text_color(t.muted_foreground)
                    .child(format!("{} of {count}", ix + 1)),
            )
            .child(
                button(
                    "gx",
                    style::remove_icon(),
                    &crate::reader::word("close"),
                    false,
                )
                .small()
                .on_click(cx.listener(move |this, _, window, cx| close(this, window, cx, &f1))),
            );
        let body = h_flex()
            .flex_1()
            .min_h_0()
            .w_full()
            .gap_2()
            .child(
                button("gp", prev, "Previous picture", ix == 0)
                    .on_click(cx.listener(move |this, _, _, cx| step(this, -1, &f2, cx))),
            )
            .child(div().flex_1().min_w_0().h_full().child(picture))
            .child(
                button("gn", next, "Next picture", ix + 1 >= count)
                    .on_click(cx.listener(move |this, _, _, cx| step(this, 1, &f3, cx))),
            );
        let mut card = v_flex()
            .id(self.eid_as("gv", id, frame))
            .test_support()
            .role(Role::Dialog)
            .aria_label(shot.alt.clone())
            .track_focus(&focus)
            .focus_trap(self.eid_as("gt", id, frame), &focus)
            .occlude()
            .size_full()
            .p_4()
            .gap_3()
            .bg(t.background)
            .text_color(t.foreground)
            .child(head)
            .child(body);
        if let Some(c) = &shot.caption {
            card = card.child(div().text_sm().text_center().child(c.clone()));
        }
        let card = card.on_key_down(cx.listener(move |this, ev: &KeyDownEvent, window, cx| {
            match ev.keystroke.key.as_str() {
                "escape" => close(this, window, cx, &f4),
                "left" => step(this, -1, &f4, cx),
                "right" => step(this, 1, &f4, cx),
                _ => return,
            }
            cx.stop_propagation();
        }));
        Some(
            div()
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(card)
                .into_any_element(),
        )
    }
}
