// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! A table's columns, from its `Column` children or its `columns` prop, and the text each
//! row shows in them, which the filter matches, and the totals row under the rows.

use ui::{
    AnyElement, Context, FontWeight, IntoElement, ParentElement, Styled, component::h_flex, div,
};
use views_expr::Value;
use views_ir::{Kind, NodeId};
use views_runtime::{Frame, Total};

use crate::{ViewPane, style};

/// One column of a table, read once for the table.
pub(crate) struct Col {
    pub(crate) key: String,
    pub(crate) label: String,
    pub(crate) format: String,
    /// The ISO 4217 code a `currency` column writes its money in.
    pub(crate) currency: String,
    pub(crate) align: String,
    pub(crate) sortable: bool,
    /// The `Column` node whose children draw each cell.
    pub(crate) cell: Option<NodeId>,
    /// Those children are only text and inline tags: one paragraph per cell.
    pub(crate) sentence: bool,
    /// The total drawn under the rows.
    pub(crate) total: Option<Total>,
}

impl ViewPane {
    pub(crate) fn columns(&self, id: NodeId, frame: &Frame, rows: &[Value]) -> Vec<Col> {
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
                        currency: self.s(k, "currency", frame).unwrap_or_else(usd),
                        align: self.s(k, "align", frame).unwrap_or_default(),
                        sortable: !key.is_empty()
                            && if self.rt.has(k, "sortable") {
                                self.flag(k, "sortable", frame)
                            } else {
                                all
                            },
                        cell: filled.then_some(k),
                        sentence,
                        total: self.s(k, "total", frame).and_then(|t| Total::parse(&t)),
                        key,
                    }
                })
                .collect();
        }
        let plain = |key: String| Col {
            label: key.clone(),
            format: String::new(),
            currency: usd(),
            align: String::new(),
            sortable: all,
            cell: None,
            sentence: false,
            total: None,
            key,
        };
        // An empty `columns` is no columns given: the first row's fields, as while it streams.
        match self.rt.eval(id, "columns", frame) {
            Value::List(l) if !l.is_empty() => l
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
                            currency: match c.field("currency") {
                                Value::Str(s) if !s.trim().is_empty() => s.to_string(),
                                _ => usd(),
                            },
                            align: c.field("align").to_text(),
                            sortable: if own.is_null() { all } else { own.truthy() },
                            cell: None,
                            sentence: false,
                            total: Total::parse(&c.field("total").to_text()),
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
}

fn usd() -> String {
    "USD".into()
}

impl Col {
    /// What this column's cell of `row` shows, in the reader's locale.
    pub(crate) fn text(&self, row: &Value) -> String {
        let v = views_runtime::cell(row, &self.key);
        let loc = crate::reader::locale();
        views_runtime::cell_text_in(&v, &self.format, &self.currency, &loc)
    }
}

/// The text a row shows in each column with a key: what the filter matches. A column that
/// draws its own components is matched by its key's field, and not at all without a key.
pub(crate) fn shown_texts(cols: &[Col], row: &Value) -> Vec<String> {
    cols.iter()
        .filter(|c| !c.key.is_empty())
        .map(|c| c.text(row))
        .collect()
}

impl ViewPane {
    /// The text of each totals cell over the rows the filter kept, on every page; None when
    /// no column has a total.
    pub(crate) fn totals(
        &self,
        cols: &[Col],
        rows: &[Value],
        kept: &[usize],
    ) -> Option<Vec<String>> {
        cols.iter().any(|c| c.total.is_some()).then(|| {
            cols.iter()
                .map(|c| match c.total {
                    Some(t) if !c.key.is_empty() => {
                        let cells: Vec<Value> = kept
                            .iter()
                            .map(|&i| views_runtime::cell(&rows[i], &c.key))
                            .collect();
                        t.text_in(&cells, &c.format, &c.currency, &crate::reader::locale())
                    }
                    _ => String::new(),
                })
                .collect()
        })
    }

    /// The totals row: one cell per column, aligned as the column, on the header's surface.
    pub(crate) fn totals_row(
        &mut self,
        id: NodeId,
        frame: &Frame,
        cols: &[Col],
        texts: Vec<String>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = style::tokens(cx);
        let mut row = h_flex()
            .bg(theme.table_head)
            .text_color(theme.table_head_foreground)
            .text_sm()
            .font_weight(FontWeight::MEDIUM)
            .border_t_1()
            .border_color(theme.table_row_border);
        for (j, (c, t)) in cols.iter().zip(texts).enumerate() {
            let d = div().flex_1().min_w_0().px_3().py_2().truncate();
            let d = if c.align == "right" {
                d.text_right()
            } else {
                d
            };
            // Text IDs after the header's, so a selection here is its own.
            let key = self.key(id, frame);
            let outer = (self.sel.cell_at).replace(crate::copy::CellAt::new(&key, usize::MAX, j));
            let text = self.text_el(id, frame, cols.len() + j, t, cx);
            self.sel.cell_at = outer;
            row = row.child(d.child(text));
        }
        row.into_any_element()
    }
}
