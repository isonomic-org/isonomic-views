// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The table: columns with formats and alignment over rows of data. Every cell is text a
//! reader can select.

use ui::{
    AnyElement, Context, FontWeight, IntoElement, ParentElement, Styled,
    component::{h_flex, v_flex},
    div,
};
use views_expr::Value;
use views_ir::NodeId;
use views_runtime::Frame;

use crate::{ViewPane, style};

impl ViewPane {
    pub(crate) fn table(
        &mut self,
        id: NodeId,
        frame: &Frame,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = style::tokens(cx);
        let rows = self.rt.eval(id, "rows", frame);
        let rows = rows.as_list().unwrap_or(&[]).to_vec();
        let mut cols: Vec<(String, String, String, String)> = Vec::new();
        match self.rt.eval(id, "columns", frame) {
            Value::List(l) => {
                for c in l.iter() {
                    match c {
                        Value::Map(_) => {
                            let key = c.field("key").to_text();
                            let label = c.field("label");
                            cols.push((
                                key.clone(),
                                if label.is_null() {
                                    key
                                } else {
                                    label.to_text()
                                },
                                c.field("format").to_text(),
                                c.field("align").to_text(),
                            ));
                        }
                        other => cols.push((
                            other.to_text(),
                            other.to_text(),
                            String::new(),
                            String::new(),
                        )),
                    }
                }
            }
            _ => {
                if let Some(Value::Map(m)) = rows.first() {
                    cols = m
                        .keys()
                        .map(|k| (k.clone(), k.clone(), String::new(), String::new()))
                        .collect();
                }
            }
        }
        if rows.is_empty() {
            let empty = self
                .s(id, "empty", frame)
                .unwrap_or_else(|| "No rows.".into());
            return div()
                .p_3()
                .text_sm()
                .text_color(theme.muted_foreground)
                .child(empty)
                .into_any_element();
        }
        let n = cols.len();
        let cell = |this: &mut Self, slot: usize, text: String, align: &str| {
            let d = div()
                .flex_1()
                .min_w_0()
                .px_3()
                .py_2()
                .truncate()
                .child(this.text_el(id, frame, slot, text, cx));
            if align == "right" { d.text_right() } else { d }
        };
        let mut header = h_flex()
            .bg(theme.table_head)
            .text_color(theme.table_head_foreground)
            .text_sm()
            .font_weight(FontWeight::MEDIUM);
        for (j, (_, l, _, a)) in cols.iter().enumerate() {
            header = header.child(cell(self, j, l.clone(), a));
        }
        let max = self.rt.limits().max_list;
        let mut body = Vec::new();
        for (i, r) in rows.iter().take(max).enumerate() {
            let mut row = h_flex()
                .text_sm()
                .border_t_1()
                .border_color(theme.table_row_border);
            for (j, (k, _, f, a)) in cols.iter().enumerate() {
                let text = format_cell(&r.field(k), f);
                row = row.child(cell(self, (i + 1) * n + j, text, a));
            }
            body.push(if i % 2 == 1 {
                row.bg(theme.table_even)
            } else {
                row
            });
        }
        self.note(id, frame, &format!("{} rows", rows.len()));
        v_flex()
            .w_full()
            .border_1()
            .border_color(theme.border)
            .rounded(theme.radius)
            .overflow_hidden()
            .child(header)
            .children(body)
            .into_any_element()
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
