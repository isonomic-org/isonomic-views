// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The table: columns with formats and alignment over rows of data. A reader sorts by a
//! sortable column's header and steps through pages; a row can run actions when clicked,
//! and a `Column` with children draws components in its cells with the row in scope. Text
//! cells are text a reader can select.

use ui::{
    AnyElement, ClickEvent, Context, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, TestSupportExt, Window,
    component::{
        Disableable, Icon, Sizable,
        button::{Button, ButtonVariants},
        h_flex, v_flex,
    },
    div,
};
use views_expr::Value;
use views_ir::{Kind, NodeId};
use views_runtime::{Frame, Sort};

use crate::{ViewPane, style};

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

/// What a reader chose for one table, and what it showed last.
#[derive(Clone, Debug, Default)]
pub(crate) struct TableState {
    /// The sort the reader picked; `None` until a header is clicked, then the `sort` prop
    /// no longer counts.
    sort: Option<Option<Sort>>,
    page: usize,
    /// What the last frame showed.
    last: Option<TableView>,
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

struct Col {
    key: String,
    label: String,
    format: String,
    align: String,
    sortable: bool,
    /// The `Column` node whose children draw each cell.
    cell: Option<NodeId>,
    /// Those children are only text and inline tags: one paragraph per cell.
    sentence: bool,
}

impl ViewPane {
    fn columns(&self, id: NodeId, frame: &Frame, rows: &[Value]) -> Vec<Col> {
        let all = self.flag(id, "sortable", frame);
        let doc = self.rt.doc();
        let kids: Vec<NodeId> = doc
            .node(id)
            .map(|n| n.children.clone())
            .unwrap_or_default()
            .into_iter()
            .filter(|k| doc.node(*k).is_some_and(|c| c.is("Column")))
            .collect();
        if !kids.is_empty() {
            return kids
                .into_iter()
                .map(|k| {
                    let key = self.s(k, "key", frame).unwrap_or_default();
                    let filled = self.written(k);
                    let sentence = doc.node(k).is_some_and(|c| {
                        c.children.iter().all(|g| {
                            doc.node(*g).is_none_or(|g| {
                                g.kind != Kind::Element
                                    || views_runtime::INLINE_TAGS.contains(&g.tag.as_str())
                            })
                        })
                    });
                    Col {
                        label: self.s(k, "label", frame).unwrap_or_else(|| key.clone()),
                        format: self.s(k, "format", frame).unwrap_or_default(),
                        align: self.s(k, "align", frame).unwrap_or_default(),
                        sortable: !key.is_empty()
                            && if self.rt.has(k, "sortable") {
                                self.flag(k, "sortable", frame)
                            } else {
                                all
                            },
                        cell: filled.then_some(k),
                        sentence,
                        key,
                    }
                })
                .collect();
        }
        let plain = |key: String| Col {
            label: key.clone(),
            format: String::new(),
            align: String::new(),
            sortable: all,
            cell: None,
            sentence: false,
            key,
        };
        match self.rt.eval(id, "columns", frame) {
            Value::List(l) => l
                .iter()
                .map(|c| match c {
                    Value::Map(_) => {
                        let key = c.field("key").to_text();
                        let label = c.field("label");
                        let own = c.field("sortable");
                        Col {
                            label: if label.is_null() {
                                key.clone()
                            } else {
                                label.to_text()
                            },
                            format: c.field("format").to_text(),
                            align: c.field("align").to_text(),
                            sortable: if own.is_null() { all } else { own.truthy() },
                            cell: None,
                            sentence: false,
                            key,
                        }
                    }
                    other => plain(other.to_text()),
                })
                .collect(),
            _ => match rows.first() {
                Some(Value::Map(m)) => m.keys().cloned().map(plain).collect(),
                _ => vec![],
            },
        }
    }

    pub(crate) fn table(
        &mut self,
        id: NodeId,
        frame: &Frame,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = style::tokens(cx);
        // `rows` is evaluated once, by the runtime, which keeps at most `max_list` of them
        // and says so when it drops the rest.
        let frames = self.rt.row_frames(id, frame);
        self.rows.note(id, frame, &frames);
        let max = self.rt.limits().max_list;
        let rows: Vec<Value> = frames
            .iter()
            .map(|f| f.item().cloned().unwrap_or(Value::Null))
            .collect();
        let cols = self.columns(id, frame, &rows);
        let key = self.key(id, frame);
        if rows.is_empty() {
            // Keep the reader's sort and page: `rows` is often empty for a moment while it
            // reloads. Only what the last frame showed goes.
            if let Some(st) = self.tables.get_mut(&key) {
                st.last = None;
            }
            let empty = self
                .s(id, "empty", frame)
                .unwrap_or_else(|| "No rows.".into());
            self.note(id, frame, &empty);
            return div()
                .p_3()
                .text_sm()
                .text_color(theme.muted_foreground)
                .child(empty)
                .into_any_element();
        }
        let state = self.tables.get(&key).cloned().unwrap_or_default();
        let sort = state
            .sort
            .clone()
            .unwrap_or_else(|| self.s(id, "sort", frame).and_then(|s| Sort::parse(&s)))
            .filter(|s| cols.iter().any(|c| c.key == s.key));
        let order = views_runtime::order(&rows, sort.as_ref());
        let size = self
            .num(id, "pageSize", frame)
            .filter(|n| n.is_finite() && *n >= 1.0)
            .map_or(0, |n| n.min(max as f64) as usize);
        let page = views_runtime::page(order.len(), size, state.page);
        let shown: Vec<usize> = order[page.start..page.end].to_vec();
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
                ..state
            },
        );
        let clickable = self.rt.has(id, "onRowClick");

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
                header = header.child(cell.truncate().child(self.text_el(
                    id,
                    frame,
                    j,
                    c.label.clone(),
                    cx,
                )));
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
            for (j, c) in cols.iter().enumerate() {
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
                        let text = format_cell(&r.field(&c.key), &c.format);
                        // Keyed on the row's frame (see `table_text_id`), so a selection
                        // follows the row.
                        d.truncate().child(self.text_el(id, &rf, j, text, cx))
                    }
                };
                row = row.child(d);
            }
            if clickable {
                let ev = r.clone();
                row = row
                    .cursor_pointer()
                    .hover(|s| s.bg(theme.table_hover))
                    .on_click(cx.listener(move |this, click: &ClickEvent, _, cx| {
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

        let mut table = v_flex()
            .w_full()
            .border_1()
            .border_color(theme.border)
            .rounded(theme.radius)
            .overflow_hidden()
            .child(header)
            .children(body);
        let range = views_runtime::page_text(&page, order.len());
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
                                    .accessibility_label("Previous page")
                                    .disabled(page.page == 0)
                                    .on_click(earlier),
                            )
                            .child(
                                Button::new(self.eid_as(&TablePart::Later.tag(), id, frame))
                                    .ghost()
                                    .small()
                                    .icon(forward)
                                    .accessibility_label("Next page")
                                    .disabled(page.page + 1 >= page.pages)
                                    .on_click(later),
                            ),
                    ),
            );
        }
        let note = if size > 0 {
            range
        } else {
            format!("{} rows", rows.len())
        };
        self.note(id, frame, &note);
        table.into_any_element()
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

fn format_cell(v: &Value, format: &str) -> String {
    match (format, v) {
        ("currency", Value::Num(n)) => views_expr::currency(*n, "USD", None),
        ("number", Value::Num(n)) => views_expr::grouped(*n, if n.fract() == 0.0 { 0 } else { 2 }),
        ("percent", Value::Num(n)) => views_expr::percent(*n, 0),
        ("date", Value::Date(d)) => views_expr::format_date(*d, "MMM d, yyyy"),
        ("date", Value::Str(s)) => views_expr::parse_date(s).map_or_else(
            || s.to_string(),
            |d| views_expr::format_date(d, "MMM d, yyyy"),
        ),
        _ => v.to_text(),
    }
}
