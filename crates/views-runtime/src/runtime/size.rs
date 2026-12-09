// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! How big stored state may grow. A write is measured whole, so a value that holds itself
//! twice (`set(local.a, [local.a, local.a])`) cannot double the scope on every press.

use views_expr::Value;
use views_ir::Limits;

use crate::Runtime;

impl Runtime {
    /// Check a write of `value` at `path` before it is stored: every list in the value holds
    /// at most `max_list` items, every record at most `max_record_fields` fields, a record the
    /// write adds a field to stays within that width, and the whole scope after the write
    /// stays within `max_state_values` values and `max_state_text` bytes. An error says which
    /// limit, and nothing is stored.
    pub(crate) fn check_size(
        &self,
        path: &[String],
        value: &Value,
        scope_before: &Value,
        scope_after: &Value,
    ) -> Result<(), String> {
        let lim = &self.limits;
        let mut m = Measure::new(lim);
        m.walk(value, true);
        if m.over.is_none() {
            m.widened(scope_before, scope_after, path);
        }
        if m.over.is_none() {
            let mut whole = Measure::new(lim);
            whole.walk(scope_after, false);
            m.over = whole.over;
        }
        let Some(over) = m.over else {
            return Ok(());
        };
        self.over_cap.set(true);
        let scope = path.first().map_or("state", String::as_str);
        Err(match over {
            Over::List => format!("a list may hold at most {} items", lim.max_list),
            Over::Record => {
                format!("a record may hold at most {} fields", lim.max_record_fields)
            }
            Over::Values => format!(
                "{scope} may hold at most {} values; the write would pass it",
                lim.max_state_values
            ),
            _ => format!(
                "{scope} may hold at most {} bytes of text; the write would pass it",
                lim.max_state_text
            ),
        })
    }
}

#[derive(Clone, Copy, Debug)]
enum Over {
    List,
    Record,
    Values,
    Text,
}

/// A walk that stops at the first limit passed, so its cost is bounded by the limits and
/// not by how often a shared value repeats inside another.
struct Measure<'a> {
    lim: &'a Limits,
    values: usize,
    text: usize,
    over: Option<Over>,
}

impl<'a> Measure<'a> {
    fn new(lim: &'a Limits) -> Self {
        Measure {
            lim,
            values: 0,
            text: 0,
            over: None,
        }
    }

    fn walk(&mut self, v: &Value, widths: bool) {
        if self.over.is_some() {
            return;
        }
        self.values += 1;
        if self.values > self.lim.max_state_values {
            self.over = Some(Over::Values);
            return;
        }
        match v {
            Value::Str(s) => self.add_text(s.len()),
            Value::List(l) => {
                if widths && l.len() > self.lim.max_list {
                    self.over = Some(Over::List);
                    return;
                }
                for it in l.iter() {
                    self.walk(it, widths);
                }
            }
            Value::Map(m) => {
                if widths && m.len() > self.lim.max_record_fields {
                    self.over = Some(Over::Record);
                    return;
                }
                for (k, it) in m.iter() {
                    self.add_text(k.len());
                    self.walk(it, widths);
                }
            }
            _ => {}
        }
    }

    fn add_text(&mut self, n: usize) {
        self.text = self.text.saturating_add(n);
        if self.text > self.lim.max_state_text && self.over.is_none() {
            self.over = Some(Over::Text);
        }
    }

    /// The record that holds the written field (the last record on `path`) after the write,
    /// when the write added that field to it: the only way a write makes a record wider. A
    /// field the record already had may change however wide the record is.
    fn widened(&mut self, before: &Value, after: &Value, path: &[String]) {
        let Some((key, parent)) = path.get(1..).and_then(<[String]>::split_last) else {
            return;
        };
        if let Value::Map(old) = before.at_path(parent)
            && old.contains_key(key.as_str())
        {
            return;
        }
        if let Value::Map(m) = after.at_path(parent)
            && m.len() > self.lim.max_record_fields
        {
            self.over = Some(Over::Record);
        }
    }
}
