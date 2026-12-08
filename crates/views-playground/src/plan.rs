// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The parts of the playground that need no window: the diagnostics pane's lines and the
//! chunks a replay feeds.

use views_ir::{Diagnostic, markup::line_col};

/// The most diagnostics the pane lists below its count.
pub const MAX_LISTED: usize = 40;

/// The diagnostics pane as lines: the count, then at most [`MAX_LISTED`] entries as
/// `line:col code message  (hint)`. A diagnostic with no place in the source has no
/// `line:col`.
pub fn diagnostic_lines(src: &str, diags: &[Diagnostic]) -> Vec<String> {
    let mut out = vec![format!("{} diagnostics", diags.len())];
    out.extend(diags.iter().take(MAX_LISTED).map(|d| {
        let at = d
            .span
            .map(|s| {
                let (line, col) = line_col(src, s.start);
                format!("{line}:{col} ")
            })
            .unwrap_or_default();
        let hint = d
            .hint
            .as_ref()
            .map(|h| format!("  ({h})"))
            .unwrap_or_default();
        format!("{at}{} {}{hint}", d.code, d.message)
    }));
    out
}

/// The chunks a replay feeds, one per tick: `per_tick` characters each (at least one), ending
/// at `stop_at` bytes when given, moved back to the start of a character it falls inside.
pub fn replay_chunks(src: &str, per_tick: usize, stop_at: Option<usize>) -> Vec<String> {
    let mut end = stop_at.unwrap_or(src.len()).min(src.len());
    while !src.is_char_boundary(end) {
        end -= 1;
    }
    let chars: Vec<char> = src[..end].chars().collect();
    chars
        .chunks(per_tick.max(1))
        .map(|c| c.iter().collect())
        .collect()
}
