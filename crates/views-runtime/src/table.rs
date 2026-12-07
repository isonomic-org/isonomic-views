// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Sorting and paging of a table's rows. The order a reader picks lives in the renderer; the
//! rules for it live here, so they are the same everywhere and tested without a window.

use std::cmp::Ordering;

use views_expr::Value;

/// A sort a reader asked for: the column's key and the direction.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sort {
    pub key: String,
    pub desc: bool,
}

impl Sort {
    /// Read a `sort` prop: `"price"` sorts up by price, `"-price"` down. Blank is no sort.
    pub fn parse(s: &str) -> Option<Sort> {
        let s = s.trim();
        let (key, desc) = match s.strip_prefix('-') {
            Some(k) => (k.trim(), true),
            None => (s.strip_prefix('+').unwrap_or(s).trim(), false),
        };
        (!key.is_empty()).then(|| Sort {
            key: key.to_string(),
            desc,
        })
    }

    /// The sort after a click on the header of column `key`: up, then down, then none.
    pub fn next(current: Option<&Sort>, key: &str) -> Option<Sort> {
        match current {
            Some(s) if s.key == key && !s.desc => Some(Sort {
                key: key.to_string(),
                desc: true,
            }),
            Some(s) if s.key == key => None,
            _ => Some(Sort {
                key: key.to_string(),
                desc: false,
            }),
        }
    }
}

/// The positions of `rows` in the order of `sort`. The sort is stable, so rows that tie keep
/// their order; rows without a value in the column come last in either direction.
pub fn order(rows: &[Value], sort: Option<&Sort>) -> Vec<usize> {
    let mut ix: Vec<usize> = (0..rows.len()).collect();
    let Some(s) = sort else {
        return ix;
    };
    let cells: Vec<Value> = rows.iter().map(|r| r.field(&s.key)).collect();
    ix.sort_by(|&a, &b| {
        let (x, y) = (&cells[a], &cells[b]);
        match (blank(x), blank(y)) {
            (true, true) => Ordering::Equal,
            (true, false) => Ordering::Greater,
            (false, true) => Ordering::Less,
            (false, false) => {
                let o = compare_cells(x, y);
                if s.desc { o.reverse() } else { o }
            }
        }
    });
    ix
}

fn blank(v: &Value) -> bool {
    match v {
        Value::Null => true,
        Value::Str(s) => s.trim().is_empty(),
        Value::Num(n) => n.is_nan(),
        _ => false,
    }
}

/// Numbers by size, dates by day, text without regard to case (and numbers in text by
/// size, so "Item 9" comes before "Item 10"). Values of different kinds go in a fixed order.
fn compare_cells(a: &Value, b: &Value) -> Ordering {
    match (a, b) {
        (Value::Num(x), Value::Num(y)) => x.total_cmp(y),
        (Value::Date(x), Value::Date(y)) => x.cmp(y),
        (Value::Bool(x), Value::Bool(y)) => x.cmp(y),
        (Value::Str(x), Value::Str(y)) => natural(x, y).then_with(|| x.cmp(y)),
        _ => rank(a)
            .cmp(&rank(b))
            .then_with(|| a.to_text().cmp(&b.to_text())),
    }
}

fn rank(v: &Value) -> u8 {
    match v {
        Value::Bool(_) => 0,
        Value::Num(_) => 1,
        Value::Date(_) => 2,
        Value::Str(_) => 3,
        _ => 4,
    }
}

/// Text order without case, with runs of digits compared by their value.
fn natural(a: &str, b: &str) -> Ordering {
    let (mut x, mut y) = (a.chars().peekable(), b.chars().peekable());
    loop {
        match (x.peek().copied(), y.peek().copied()) {
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(c), Some(d)) if c.is_ascii_digit() && d.is_ascii_digit() => {
                let (m, n) = (digits(&mut x), digits(&mut y));
                let o = m.len().cmp(&n.len()).then_with(|| m.cmp(&n));
                if o != Ordering::Equal {
                    return o;
                }
            }
            (Some(c), Some(d)) => {
                let o = c.to_lowercase().cmp(d.to_lowercase());
                if o != Ordering::Equal {
                    return o;
                }
                x.next();
                y.next();
            }
        }
    }
}

/// A run of digits without its leading zeros.
fn digits(it: &mut std::iter::Peekable<std::str::Chars>) -> String {
    let mut s = String::new();
    while let Some(c) = it.peek().copied().filter(char::is_ascii_digit) {
        if !(s.is_empty() && c == '0') {
            s.push(c);
        }
        it.next();
    }
    s
}

/// One page of a table: the rows from `start` up to `end`, page `page` of `pages`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Page {
    pub start: usize,
    pub end: usize,
    pub page: usize,
    pub pages: usize,
}

/// The page `wanted` (counted from zero) of `total` rows, `size` to a page. A size of zero
/// is one page with every row; a page past the end is the last page.
pub fn page(total: usize, size: usize, wanted: usize) -> Page {
    if size == 0 || total == 0 {
        return Page {
            start: 0,
            end: total,
            page: 0,
            pages: 1,
        };
    }
    let pages = total.div_ceil(size);
    let page = wanted.min(pages - 1);
    let start = page * size;
    Page {
        start,
        end: (start + size).min(total),
        page,
        pages,
    }
}

/// The text under a paged table: "11–20 of 42".
pub fn page_text(p: &Page, total: usize) -> String {
    if total == 0 {
        return "0 of 0".into();
    }
    format!("{}–{} of {total}", p.start + 1, p.end)
}
