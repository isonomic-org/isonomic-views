// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! What a table's cells hold and show, which rows a filter keeps, and a column's total. The
//! renderer draws them; the rules live here, so they are tested without a window.

use views_expr::Value;

/// The value of column `key` in `row`. A field of exactly that name wins; otherwise a key
/// with dots follows the path (`customer.name`, `items.0.name`). A row that is not a record,
/// and a field it lacks, give null, which draws a blank cell.
pub fn cell(row: &Value, key: &str) -> Value {
    let Value::Map(m) = row else {
        return Value::Null;
    };
    match m.get(key) {
        Some(v) => v.clone(),
        None if key.contains('.') => row.at_path(&key.split('.').collect::<Vec<_>>()),
        None => Value::Null,
    }
}

/// A cell's value as the column's `format` writes it. A value the format does not take is
/// shown as its text, and null and a number that is none (NaN) as nothing. A list shows its
/// items and a record its fields as `name: value`, each joined by ", ".
pub fn cell_text(v: &Value, format: &str) -> String {
    match (format, v) {
        (_, Value::Num(n)) if n.is_nan() => String::new(),
        (_, Value::Map(m)) => (m.iter())
            .map(|(k, v)| format!("{k}: {}", cell_text(v, "")))
            .collect::<Vec<_>>()
            .join(", "),
        (_, Value::List(l)) => (l.iter())
            .map(|v| cell_text(v, ""))
            .collect::<Vec<_>>()
            .join(", "),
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

/// A table's `filter` text ready to match: without the spaces around it and without case.
/// None when it is blank, so every row is kept.
pub fn filter_text(q: &str) -> Option<String> {
    let q = q.trim();
    (!q.is_empty()).then(|| q.to_lowercase())
}

/// Whether a row whose cells show `shown` passes a filter made by `filter_text`: some cell
/// contains the whole filter, without regard to case.
pub fn keeps<S: AsRef<str>>(shown: &[S], q: &str) -> bool {
    shown.iter().any(|t| t.as_ref().to_lowercase().contains(q))
}

/// The total a `Column` draws under the rows.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Total {
    Sum,
    Avg,
    Min,
    Max,
    Count,
}

impl Total {
    /// Read a `total` prop; None for anything else.
    pub fn parse(s: &str) -> Option<Total> {
        Some(match s.trim() {
            "sum" => Total::Sum,
            "avg" => Total::Avg,
            "min" => Total::Min,
            "max" => Total::Max,
            "count" => Total::Count,
            _ => return None,
        })
    }

    /// The total of a column's cells. `count` is how many cells hold a value (not null, not
    /// blank text); the others take only the numbers that are not NaN and skip the rest. None
    /// when no number is left, or the result is not a number (infinities that cancel): an
    /// empty cell.
    pub fn of(self, cells: &[Value]) -> Option<f64> {
        if self == Total::Count {
            let n = cells.iter().filter(|v| !blank(v)).count();
            return Some(n as f64);
        }
        let nums: Vec<f64> = cells
            .iter()
            .filter_map(|v| match v {
                Value::Num(n) if !n.is_nan() => Some(*n),
                _ => None,
            })
            .collect();
        if nums.is_empty() {
            return None;
        }
        let sum = || nums.iter().sum::<f64>();
        let r = match self {
            Total::Sum => sum(),
            Total::Avg => sum() / nums.len() as f64,
            Total::Min => nums.iter().copied().fold(f64::INFINITY, f64::min),
            _ => nums.iter().copied().fold(f64::NEG_INFINITY, f64::max),
        };
        (!r.is_nan()).then_some(r)
    }

    /// The text of the totals cell: the column's format for a sum, mean, least or largest,
    /// a plain whole number for a count; blank when there is no total.
    pub fn text(self, cells: &[Value], format: &str) -> String {
        match (self, self.of(cells)) {
            (_, None) => String::new(),
            (Total::Count, Some(n)) => views_expr::grouped(n, 0),
            (_, Some(n)) => cell_text(&Value::Num(n), format),
        }
    }
}

fn blank(v: &Value) -> bool {
    match v {
        Value::Null => true,
        Value::Str(s) => s.trim().is_empty(),
        _ => false,
    }
}
