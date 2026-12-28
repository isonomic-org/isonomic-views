// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The table: columns with formats and alignment over rows of data. A reader sorts by a
//! sortable column's header and steps through pages; a row can run actions when clicked,
//! and a `Column` with children draws components in its cells with the row in scope. Text
//! cells are text a reader can select.

use ui::{
    AnyElement, ClickEvent, Context, FontWeight, InteractiveElement, IntoElement, KeyDownEvent,
    ParentElement, ScrollHandle, StatefulInteractiveElement, Styled, TestSupportExt, Window,
    component::{
        Disableable, Icon, Sizable,
        button::{Button, ButtonVariants},
        h_flex, v_flex,
    },
    div, px,
};
use views_expr::Value;
use views_ir::NodeId;
use views_runtime::{Frame, Inst, Sort};

use crate::{ViewPane, style, table_cols::shown_texts, table_keys::cursor_at};

/// A part of a table a reader can press. For tests.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TablePart {
    /// The header of the column at this position.
    Header(usize),
    /// The row at this position of `rows`; its element ID follows the row's `key`.
    Row(usize),
    /// The buttons for the previous and the next page.
    Earlier,
    Later,
}

impl TablePart {
    fn tag(self) -> String {
        match self {
            TablePart::Header(i) => format!("th{i}-"),
            TablePart::Row(_) => ROW.into(),
            TablePart::Earlier => "tp-".into(),
            TablePart::Later => "tn-".into(),
        }
    }
}

/// The tag of a row's element ID; the row's frame tells the rows apart.
const ROW: &str = "tr-";
/// The least width of a column, in size steps: past it, the table scrolls sideways.
const COLUMN_MIN: u16 = 20;

/// What a reader chose for one table, and what it showed last.
#[derive(Clone, Debug, Default)]
pub(crate) struct TableState {
    /// The sort the reader picked; `None` until a header is clicked, then the `sort` prop
    /// no longer counts.
    sort: Option<Option<Sort>>,
    pub(crate) page: usize,
    /// What the last frame showed.
    pub(crate) last: Option<TableView>,
    /// The row the keys move from, by its instance (which follows its `key`), and its place
    /// in `seq` then, for when it goes.
    pub(crate) cursor: Option<Inst>,
    pub(crate) cursor_at: usize,
    /// That row's position in `rows`, and whether its focus ring showed. For tests.
    pub(crate) cursor_row: Option<(usize, bool)>,
    /// The rows the filter kept, in the order shown, across every page; and the page size.
    pub(crate) seq: Vec<Inst>,
    pub(crate) size: usize,
    /// The text of each totals cell, when a column has a total.
    pub(crate) totals: Option<Vec<String>>,
    pub(crate) scroll: Option<ScrollHandle>,
}

/// The table as a reader sees it now. For tests and the report.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableView {
    pub sort: Option<Sort>,
    /// The page shown, from zero, and the number of pages.
    pub page: usize,
    pub pages: usize,
    /// The rows on the page, as positions in `rows`, in the order shown.
    pub rows: Vec<usize>,
}

impl ViewPane {
    pub(crate) fn table(
        &mut self,
        id: NodeId,
        frame: &Frame,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = style::tokens(cx);
        // `rows` is evaluated once, by the runtime, which keeps at most `max_list` of them
        // and says so when it drops the rest. Rows that are not a list are no rows.
        let (frames, cut) = self.rt.row_items(id, frame);
        self.rows.note(id, frame, &frames);
        let max = self.rt.limits().max_list;
        let rows: Vec<Value> = frames
            .iter()
            .map(|f| f.item().cloned().unwrap_or(Value::Null))
            .collect();
        let cols = self.columns(id, frame, &rows);
        let key = self.key(id, frame);
        let state = self.tables.get(&key).cloned().unwrap_or_default();
        let sort = state
            .sort
            .clone()
            .unwrap_or_else(|| self.s(id, "sort", frame).and_then(|s| Sort::parse(&s)))
            .filter(|s| cols.iter().any(|c| c.key == s.key));
        let mut order = views_runtime::order(&rows, sort.as_ref());
        // The filter keeps rows by the text their cells show; sort and pages come after.
        let q = self.s(id, "filter", frame);
        if let Some(q) = q.as_deref().and_then(views_runtime::filter_text) {
            order.retain(|&i| views_runtime::keeps(&shown_texts(&cols, &rows[i]), &q));
        }
        if order.is_empty() {
            // Keep the reader's sort, page and row: `rows` is often empty for a moment while
            // it reloads. Only what the last frame showed goes.
            if let Some(st) = self.tables.get_mut(&key) {
                st.last = None;
            }
            let none = if rows.is_empty() {
                "table.empty"
            } else {
                "table.no_match"
            };
            let empty = (self.s(id, "empty", frame))
                .unwrap_or_else(|| crate::reader::word(none).to_string());
            self.note(id, frame, &empty);
            // A filter that hides every row says so with a search icon.
            let icon = if rows.is_empty() { "inbox" } else { "search" };
            return self.auto_empty(id, frame, empty, icon, cx);
        }
        let size = self
            .num(id, "pageSize", frame)
            .filter(|n| n.is_finite() && *n >= 1.0)
            .map_or(0, |n| n.min(max as f64) as usize);
        let page = views_runtime::page(order.len(), size, state.page);
        let shown: Vec<usize> = order[page.start..page.end].to_vec();
        let clickable = self.rt.has(id, "onRowClick");
        let focus = clickable.then(|| self.table_focus(&key, cx));
        let seq: Vec<Inst> = order.iter().map(|&i| frames[i].inst.clone()).collect();
        let at = cursor_at(
            &state,
            &seq,
            focus.as_ref().is_some_and(|f| f.is_focused(window)),
            page.start,
        );
        let ring = at.filter(|_| {
            focus.as_ref().is_some_and(|f| f.is_focused(window)) && window.last_input_was_keyboard()
        });
        let totals = self.totals(&cols, &rows, &order);
        let scroll = state.scroll.clone().unwrap_or_default();
        // Keep the page the reader asked for, not the one it was clamped to: when `rows`
        // shrinks for a moment, the reader's page comes back with them.
        self.tables.insert(
            key.clone(),
            TableState {
                last: Some(TableView {
                    sort: sort.clone(),
                    page: page.page,
                    pages: page.pages,
                    rows: shown.clone(),
                }),
                cursor: at.map(|p| seq[p].clone()),
                cursor_at: at.unwrap_or(state.cursor_at),
                cursor_row: at.map(|p| (order[p], ring.is_some())),
                seq,
                size,
                totals: totals.clone(),
                scroll: Some(scroll.clone()),
                ..state
            },
        );

        let mut header = h_flex()
            .bg(theme.table_head)
            .text_color(theme.table_head_foreground)
            .text_sm()
            .font_weight(FontWeight::MEDIUM);
        for (j, c) in cols.iter().enumerate() {
            let cell = div().flex_1().min_w_0().px_3().py_2();
            let cell = if c.align == "right" {
                cell.text_right()
            } else {
                cell
            };
            if !c.sortable {
                let outer = (self.sel.cell_at).replace(crate::copy::CellAt::new(&key, 0, j));
                let text = self.text_el(id, frame, j, c.label.clone(), cx);
                self.sel.cell_at = outer;
                header = header.child(cell.truncate().child(text));
                continue;
            }
            let on = sort.as_ref().filter(|s| s.key == c.key).map(|s| s.desc);
            let mut label = h_flex().gap_1().min_w_0().items_center();
            if c.align == "right" {
                label = label.justify_end();
            }
            label = label.child(div().truncate().child(c.label.clone()));
            if let Some(desc) = on {
                label = label.child(Icon::new(style::sort_icon(desc)).xsmall());
            }
            let (f, k) = (frame.clone(), c.key.clone());
            header = header.child(
                cell.id(self.eid_as(&TablePart::Header(j).tag(), id, frame))
                    .cursor_pointer()
                    .hover(|s| s.bg(theme.table_hover))
                    .child(label)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.sort_by(id, &f, &k);
                        cx.notify();
                    }))
                    .test_support(),
            );
        }

        let mut body = Vec::new();
        for (pos, &i) in shown.iter().enumerate() {
            let Some(rf) = frames.get(i).cloned() else {
                continue;
            };
            let r = &rows[i];
            let mut row = h_flex()
                // On the row's frame, so hover and press follow the row's `key`.
                .id(self.eid_as(ROW, id, &rf))
                .items_center()
                .text_sm()
                .border_t_1()
                .border_color(theme.table_row_border);
            if pos % 2 == 1 {
                row = row.bg(theme.table_even);
            }
            if ring == Some(page.start + pos) {
                row = row.relative().child(style::row_ring(&theme));
            }
            for (j, c) in cols.iter().enumerate() {
                let cell = crate::copy::CellAt::new(&key, pos + 1, j);
                let outer = self.sel.cell_at.replace(cell);
                let d = div().flex_1().min_w_0().px_3().py_2();
                let d = if c.align == "right" {
                    d.text_right()
                } else {
                    d
                };
                let d = match c.cell {
                    // Text and inline tags: one paragraph, as `Text` draws it, keyed on the
                    // row's frame so a selection and a pressed link follow the row.
                    Some(col) if c.sentence => d.truncate().child(self.inline(col, &rf, cx).1),
                    Some(col) => {
                        let kids = self
                            .rt
                            .doc()
                            .node(col)
                            .map(|n| n.children.clone())
                            .unwrap_or_default();
                        let mut inner = h_flex().gap_2().items_center().min_w_0();
                        if c.align == "right" {
                            inner = inner.justify_end();
                        }
                        // A press on a component in a cell is not a press on the row.
                        d.child(
                            inner
                                .id(self.eid_as(&format!("tc{j}-"), id, &rf))
                                .on_click(|_, _, cx| cx.stop_propagation())
                                .children(self.children_of_list(&kids, &rf, window, cx)),
                        )
                    }
                    None => {
                        let text = c.text(r);
                        // Keyed on the row's frame (see `table_text_id`), so a selection
                        // follows the row.
                        d.truncate().child(self.text_el(id, &rf, j, text, cx))
                    }
                };
                self.sel.cell_at = outer;
                row = row.child(d);
            }
            if let Some(focus) = focus.clone() {
                let ev = r.clone();
                let (k, at) = (key.clone(), page.start + pos);
                row = row
                    .cursor_pointer()
                    .hover(|s| s.bg(theme.table_hover))
                    .on_click(cx.listener(move |this, click: &ClickEvent, window, cx| {
                        // The row pressed is where the keys go on from.
                        if let Some(st) = this.tables.get_mut(&k) {
                            st.cursor = Some(rf.inst.clone());
                            st.cursor_at = at;
                        }
                        // After the text under the pointer has taken the view's focus.
                        let focus = focus.clone();
                        window.defer(cx, move |window, cx| window.focus(&focus, cx));
                        // A release that followed a link in a cell is the link's.
                        let at = click.mouse_position();
                        let link = this.followed_at.as_ref().map(|(i, p)| (i, Some(*p)));
                        if at.is_some() && link == Some((&rf.inst, at)) {
                            this.followed_at = None;
                            return;
                        }
                        this.fire(id, "onRowClick", &rf, ev.clone(), cx);
                    }));
            }
            body.push(row.test_support());
        }

        // With `height`, only the rows scroll, so the header (and the totals) stay put; the
        // header and the rows share one width, so their columns line up.
        let mut rows_el = v_flex().id(self.eid_as("tb-", id, frame)).w_full();
        if let Some(h) = self.s(id, "height", frame) {
            rows_el = rows_el
                .max_h(px(views_catalog::size_px(&h)))
                .overflow_y_scroll()
                .track_scroll(&scroll);
        }
        // Each column keeps a least width; a table wider than the pane scrolls sideways in its
        // own box, the header and the totals with the rows.
        let mut grid = v_flex()
            .w_full()
            .min_w(style::size(COLUMN_MIN) * cols.len() as f32)
            .child(header)
            .child(rows_el.children(body));
        if let Some(t) = totals {
            grid = grid.child(self.totals_row(id, frame, &cols, t, cx));
        }
        let mut table = v_flex()
            .id(self.eid_as("tt-", id, frame))
            .test_support()
            .w_full()
            .border_1()
            .border_color(theme.border)
            .rounded(theme.radius)
            .overflow_hidden()
            .child(
                div()
                    .id(self.eid_as("tx-", id, frame))
                    .w_full()
                    .overflow_x_scroll()
                    .child(grid),
            );
        if let Some(focus) = &focus {
            let f = frame.clone();
            let focus2 = focus.clone();
            table = table.track_focus(focus).on_key_down(cx.listener(
                move |this, ev: &KeyDownEvent, window, cx| {
                    if focus2.is_focused(window) && this.table_key(id, &f, ev, cx) {
                        cx.stop_propagation();
                        cx.notify();
                    }
                },
            ));
        }
        let of = crate::reader::word("table.of");
        let range = views_runtime::page_text_in(&page, order.len(), &of);
        if size > 0 {
            let (back, forward) = style::step_icons();
            let step = |by: isize| {
                let f = frame.clone();
                cx.listener(move |this: &mut Self, _, _, cx| {
                    this.turn_page(id, &f, by);
                    cx.notify();
                })
            };
            let (earlier, later) = (step(-1), step(1));
            table = table.child(
                h_flex()
                    .justify_between()
                    .items_center()
                    .px_3()
                    .py_1()
                    .border_t_1()
                    .border_color(theme.table_row_border)
                    .bg(theme.table_foot)
                    .text_color(theme.table_foot_foreground)
                    .text_sm()
                    .child(range.clone())
                    .child(
                        h_flex()
                            .gap_1()
                            .child(
                                Button::new(self.eid_as(&TablePart::Earlier.tag(), id, frame))
                                    .ghost()
                                    .small()
                                    .icon(back)
                                    .accessibility_label(crate::reader::word("table.previous"))
                                    .disabled(page.page == 0)
                                    .on_click(earlier),
                            )
                            .child(
                                Button::new(self.eid_as(&TablePart::Later.tag(), id, frame))
                                    .ghost()
                                    .small()
                                    .icon(forward)
                                    .accessibility_label(crate::reader::word("table.next"))
                                    .disabled(page.page + 1 >= page.pages)
                                    .on_click(later),
                            ),
                    ),
            );
        }
        let note = if size > 0 {
            range
        } else {
            format!("{} rows", order.len())
        };
        self.note(id, frame, &note);
        // Rows past the list limit are not drawn; the reader is told under the table.
        match cut {
            Some(all) => {
                let line = self.cut_note(id, frame, all, cx);
                self.note(id, frame, &note);
                v_flex()
                    .w_full()
                    .gap_1()
                    .child(table)
                    .child(line)
                    .into_any_element()
            }
            None => table.into_any_element(),
        }
    }

    fn sort_by(&mut self, id: NodeId, frame: &Frame, col: &str) {
        let start = self.s(id, "sort", frame).and_then(|s| Sort::parse(&s));
        let st = self.tables.entry(self.key(id, frame)).or_default();
        let now = st.sort.clone().unwrap_or(start);
        st.sort = Some(Sort::next(now.as_ref(), col));
        st.page = 0;
    }

    fn turn_page(&mut self, id: NodeId, frame: &Frame, by: isize) {
        let st = self.tables.entry(self.key(id, frame)).or_default();
        // Step from the page shown, which may sit before the one asked for.
        let from = st.last.as_ref().map_or(st.page, |l| l.page);
        st.page = from.saturating_add_signed(by);
    }

    /// The element ID of a part of the `Table` node `id`. For tests.
    #[doc(hidden)]
    pub fn table_part_id(&self, id: NodeId, frame: &Frame, part: TablePart) -> ui::ElementId {
        if let TablePart::Row(i) = part
            && let Some(rf) = self.rt.row_frames(id, frame).get(i)
        {
            return self.eid_as(ROW, id, rf);
        }
        self.eid_as(&part.tag(), id, frame)
    }

    /// The element ID of the text in column `col` of the row drawn in `row`, a frame from
    /// `row_frames`. It follows the row's `key`, not its position. For tests.
    #[doc(hidden)]
    pub fn table_text_id(&mut self, id: NodeId, row: &Frame, col: usize) -> ui::ElementId {
        self.text_id(id, row, col)
    }

    /// The sort, page and rows the `Table` node `id` showed in the last frame (first
    /// instance); nothing while it has no rows. For tests and the report.
    #[doc(hidden)]
    pub fn table_view(&self, id: NodeId) -> Option<TableView> {
        self.tables
            .iter()
            .filter(|((n, _), st)| *n == id && st.last.is_some())
            .min_by(|a, b| a.0.1.cmp(&b.0.1))
            .and_then(|(_, st)| st.last.clone())
    }
}
