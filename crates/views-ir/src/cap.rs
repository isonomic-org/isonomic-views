// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! One mistake repeated many times is reported once, with a count.

use std::collections::HashMap;

use crate::{Diagnostic, Severity};

/// The most diagnostics of one code and severity a capped list holds, the one that sums up
/// the rest included.
pub const MAX_PER_CODE: usize = 10;

/// Shorten a list of diagnostics so that one mistake repeated does not flood it.
///
/// Diagnostics of one code and severity that number [`MAX_PER_CODE`] or fewer are left as
/// they are. Of more:
///
/// 1. A diagnostic with the same code, severity, message and hint as an earlier one is left
///    out, and the earlier one's message ends with `(and N more like it)`. It keeps its own
///    span and node: the first place the mistake is made.
/// 2. If more than `MAX_PER_CODE` still remain, the first `MAX_PER_CODE - 1` are kept and the
///    rest are replaced, at the place of the first of them, by one diagnostic of that code
///    and severity whose message is `and N more like these` (N counts every diagnostic it
///    stands for), with the span and node of the first left out and no hint.
///
/// Order is kept otherwise. Errors and warnings of one code are counted apart, so warnings
/// never push an error out, and `ok` (no error) is the same before and after. Capping a
/// capped list changes nothing.
pub fn cap(diagnostics: Vec<Diagnostic>) -> Vec<Diagnostic> {
    type Group = (String, Severity);
    let group = |d: &Diagnostic| -> Group { (d.code.clone(), d.severity) };
    let mut total: HashMap<Group, usize> = HashMap::new();
    for d in &diagnostics {
        *total.entry(group(d)).or_insert(0) += 1;
    }
    if total.values().all(|n| *n <= MAX_PER_CODE) {
        return diagnostics;
    }
    // Step 1: in a group over the cap, fold identical repeats into the first, counting them.
    let mut first: HashMap<(String, Severity, String, Option<String>), usize> = HashMap::new();
    let mut folded: Vec<(Diagnostic, usize)> = Vec::with_capacity(diagnostics.len());
    for d in diagnostics {
        if total[&group(&d)] <= MAX_PER_CODE {
            folded.push((d, 0));
            continue;
        }
        let key = (
            d.code.clone(),
            d.severity,
            d.message.clone(),
            d.hint.clone(),
        );
        match first.get(&key) {
            Some(&i) => folded[i].1 += 1,
            None => {
                first.insert(key, folded.len());
                folded.push((d, 0));
            }
        }
    }
    // Step 2: per group still over the cap, keep the first ones and sum up the rest in one.
    let mut left: HashMap<Group, usize> = HashMap::new();
    for (d, _) in &folded {
        *left.entry(group(d)).or_insert(0) += 1;
    }
    let mut seen: HashMap<Group, usize> = HashMap::new();
    let mut summary: HashMap<Group, (usize, usize)> = HashMap::new();
    let mut out: Vec<Diagnostic> = Vec::with_capacity(folded.len());
    for (mut d, more) in folded {
        let key = group(&d);
        let n = seen.entry(key.clone()).or_insert(0);
        *n += 1;
        if left[&key] <= MAX_PER_CODE || *n < MAX_PER_CODE {
            if more > 0 {
                d.message = format!("{} (and {more} more like it)", d.message);
            }
            out.push(d);
            continue;
        }
        match summary.get_mut(&key) {
            Some((_, count)) => *count += 1 + more,
            None => {
                summary.insert(key, (out.len(), 1 + more));
                d.hint = None;
                out.push(d);
            }
        }
    }
    for (at, count) in summary.into_values() {
        out[at].message = format!("and {count} more like these");
    }
    out
}
