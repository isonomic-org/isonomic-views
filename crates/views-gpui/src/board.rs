// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `Board`: cards in columns. A card is dragged to another column or place, or moved with
//! Alt and the arrows while it has the focus; a move writes `bind` and runs `onMove`. A drop
//! names its card by its `id` (or its place), so a card another viewer moved or removed while
//! it was dragged is not moved twice. The rules of a move are in `board_moves.rs`.

use std::hash::{DefaultHasher, Hash, Hasher};

use ui::{
    AnyElement, AppContext, Context, InteractiveElement, IntoElement, KeyDownEvent, ParentElement,
    Render, SharedString, StatefulInteractiveElement, Styled, TestSupportExt, Window,
    component::{Sizable, h_flex, v_flex},
    div,
};
use views_expr::Value;
use views_ir::NodeId;
use views_runtime::{Frame, Inst};

use crate::{
    ViewPane,
    board_moves::{self, GROUP, Moved},
    display::tone_tag,
    pane::StateKey,
    style,
};

/// The height a column grows to before its cards scroll, in size steps.
const COLUMN_HEIGHT: u16 = 150;
/// The least width of a column, in size steps.
const COLUMN_WIDTH: u16 = 38;

/// A card on its way to a drop: the board it came from and the card's name there.
#[derive(Clone)]
pub(crate) struct DraggedCard {
    board: StateKey,
    card: String,
    title: SharedString,
    fill: ui::Hsla,
    ink: ui::Hsla,
    radius: ui::Pixels,
}

impl Render for DraggedCard {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .w(style::size(COLUMN_WIDTH))
            .p_2()
            .rounded(self.radius)
            .bg(self.fill)
            .text_color(self.ink)
            .text_sm()
            .shadow_md()
            .truncate()
            .child(self.title.clone())
    }
}

/// The key a card's focus is kept under: its board's instance and the card's name.
fn card_state(board: &StateKey, card: &str) -> StateKey {
    let mut h = DefaultHasher::new();
    card.hash(&mut h);
    let mut inst = board.1.0.clone();
    inst.push(h.finish());
    (board.0, Inst(inst))
}

impl ViewPane {
    /// All the cards of a board: its `bind` when it has one, else its `cards`. A move works on
    /// the whole list, so the cards past `max_list` that are not drawn are written back too.
    fn board_cards(&self, id: NodeId, frame: &Frame) -> Vec<Value> {
        let prop = if self.rt.has(id, "bind") {
            "bind"
        } else {
            "cards"
        };
        let v = self.rt.eval(id, prop, frame);
        v.as_list().unwrap_or(&[]).to_vec()
    }

    fn board_group(&self, id: NodeId, frame: &Frame) -> String {
        self.s(id, "group", frame)
            .filter(|g| !g.trim().is_empty())
            .unwrap_or_else(|| GROUP.to_string())
    }

    /// Write a move and tell the view of it. A move whose list cannot be written (one longer
    /// than `max_list`, say) is not made, and `onMove` does not run.
    fn board_moved(&mut self, id: NodeId, frame: &Frame, m: Moved, cx: &mut Context<Self>) {
        if self.rt.has(id, "bind") && self.rt.write_bind(id, frame, Value::list(m.cards)).is_err() {
            return;
        }
        self.fire(id, "onMove", frame, m.event, cx);
    }

    /// Move the card named `card` to place `index` of column `to`, if it is still on the board.
    fn board_drop(
        &mut self,
        id: NodeId,
        frame: &Frame,
        card: &str,
        to: &str,
        index: usize,
        cx: &mut Context<Self>,
    ) {
        let cards = self.board_cards(id, frame);
        let group = self.board_group(id, frame);
        let Some(from) = board_moves::find(&cards, card) else {
            return;
        };
        if let Some(m) = board_moves::move_card(&cards, &group, from, to, index) {
            self.board_moved(id, frame, m, cx);
        }
    }

    /// Act on a key pressed on a card; whether it moved the card.
    fn board_key(
        &mut self,
        id: NodeId,
        frame: &Frame,
        card: &str,
        ev: &KeyDownEvent,
        cx: &mut Context<Self>,
    ) -> bool {
        let m = ev.keystroke.modifiers;
        if !m.alt || m.control || m.platform || m.shift {
            return false;
        }
        let (dx, dy) = match ev.keystroke.key.as_str() {
            "left" => (-1, 0),
            "right" => (1, 0),
            "up" => (0, -1),
            "down" => (0, 1),
            _ => return false,
        };
        let cards = self.board_cards(id, frame);
        let group = self.board_group(id, frame);
        let cols = board_moves::columns(&self.rt.eval(id, "columns", frame));
        let Some(from) = board_moves::find(&cards, card) else {
            return false;
        };
        match board_moves::step(&cards, &group, &cols, from, dx, dy) {
            Some(moved) => {
                self.board_moved(id, frame, moved, cx);
                true
            }
            None => false,
        }
    }

    pub(crate) fn board_el(
        &mut self,
        id: NodeId,
        frame: &Frame,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = style::tokens(cx);
        let cols = board_moves::columns(&self.rt.eval(id, "columns", frame));
        let mut cards = self.board_cards(id, frame);
        cards.truncate(self.rt.limits().max_list);
        let group = self.board_group(id, frame);
        let board = self.key(id, frame);
        let empty = self
            .s(id, "empty", frame)
            .unwrap_or_else(|| "No cards".into());
        let mut words = vec![];
        let mut row = h_flex().min_w(ui::relative(1.)).items_start().gap_3();
        for (ci, (col, label)) in cols.iter().enumerate() {
            let places = board_moves::in_column(&cards, &group, col);
            words.push(format!("{label}: {}", places.len()));
            let head = h_flex()
                .gap_2()
                .items_center()
                .px_1()
                .child(
                    div()
                        .text_sm()
                        .font_weight(ui::FontWeight::SEMIBOLD)
                        .truncate()
                        .child(label.clone()),
                )
                .child(tone_tag(None).small().child(places.len().to_string()));
            let mut list = v_flex()
                .id(self.eid_as(&format!("bdl{ci}_"), id, frame))
                .gap_2()
                .max_h(style::size(COLUMN_HEIGHT))
                .overflow_y_scroll();
            if places.is_empty() {
                list = list.child(
                    div()
                        .p_2()
                        .text_sm()
                        .text_color(theme.muted_foreground)
                        .child(empty.clone()),
                );
            }
            for (pos, &at) in places.iter().enumerate() {
                let el = self.board_card(
                    id,
                    frame,
                    &board,
                    &cards[at],
                    at,
                    (col, label, pos, places.len()),
                    window,
                    cx,
                );
                list = list.child(el);
            }
            let (f, to, end) = (frame.clone(), col.clone(), places.len());
            let me = board.clone();
            let over = theme.accent;
            let column = v_flex()
                .id(self.eid_as(&format!("bdc{ci}_"), id, frame))
                .test_support()
                .role(ui::Role::List)
                .aria_label(format!("{label}, {} cards", places.len()))
                .flex_1()
                .min_w(style::size(COLUMN_WIDTH))
                .p_2()
                .gap_2()
                .rounded(theme.radius_lg)
                .bg(theme.muted)
                .drag_over::<DraggedCard>(move |s, _, _, _| s.bg(over))
                .on_drop(cx.listener(move |this, d: &DraggedCard, _, cx| {
                    if d.board == me {
                        this.board_drop(id, &f, &d.card, &to, end, cx);
                    }
                }))
                .child(head)
                .child(list);
            row = row.child(column);
        }
        self.note(id, frame, &words.join("\n"));
        div()
            .id(self.eid(id, frame))
            .test_support()
            .role(ui::Role::Group)
            .w_full()
            .overflow_x_scroll()
            .child(row)
            .into_any_element()
    }

    #[allow(clippy::too_many_arguments)]
    fn board_card(
        &mut self,
        id: NodeId,
        frame: &Frame,
        board: &StateKey,
        card: &Value,
        at: usize,
        (col, label, pos, count): (&str, &str, usize, usize),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = style::tokens(cx);
        let name = board_moves::card_key(card, at);
        let title = card.field("title").to_text();
        let body = card.field("body").to_text();
        let badge = card.field("badge").to_text();
        let focus = self.table_focus(&card_state(board, &name), cx);
        let ring = focus.is_focused(window) && window.last_input_was_keyboard();
        let dragged = DraggedCard {
            board: board.clone(),
            card: name.clone(),
            title: title.clone().into(),
            fill: theme.background,
            ink: theme.foreground,
            radius: theme.radius,
        };
        let (f, k) = (frame.clone(), name.clone());
        let (f2, to) = (frame.clone(), col.to_string());
        let me = board.clone();
        let (hover, line) = (theme.table_hover, theme.primary);
        let mut el = v_flex()
            .id(self.eid_as(&format!("bdk{at}_"), id, frame))
            .test_support()
            .role(ui::Role::ListItem)
            .aria_label(format!("{title}, in {label}, {} of {count}", pos + 1))
            .track_focus(&focus)
            .w_full()
            .p_2()
            .gap_1()
            .rounded(theme.radius)
            .border_1()
            .border_color(if ring { theme.ring } else { theme.border })
            .bg(theme.background)
            .cursor_grab()
            .hover(move |s| s.bg(hover))
            .drag_over::<DraggedCard>(move |s, _, _, _| s.border_t_2().border_color(line))
            .on_key_down(cx.listener(move |this, ev: &KeyDownEvent, _, cx| {
                if this.board_key(id, &f, &k, ev, cx) {
                    cx.stop_propagation();
                }
            }))
            .on_drag(dragged, |d, _, _, cx| cx.new(|_| d.clone()))
            .on_drop(cx.listener(move |this, d: &DraggedCard, _, cx| {
                if d.board == me {
                    cx.stop_propagation();
                    this.board_drop(id, &f2, &d.card, &to, pos, cx);
                }
            }))
            .child(
                div()
                    .text_sm()
                    .font_weight(ui::FontWeight::MEDIUM)
                    .child(title),
            );
        if !body.trim().is_empty() {
            el = el.child(
                div()
                    .text_xs()
                    .text_color(theme.muted_foreground)
                    .child(body),
            );
        }
        if !badge.trim().is_empty() {
            let tone = card.field("tone").to_text();
            el = el.child(h_flex().child(tone_tag(Some(tone.as_str())).small().child(badge)));
        }
        if self.rt.has(id, "onCardClick") {
            let (f, ev) = (frame.clone(), card.clone());
            el = el.on_click(cx.listener(move |this, _, _, cx| {
                this.fire(id, "onCardClick", &f, ev.clone(), cx);
            }));
        }
        el.into_any_element()
    }
}
