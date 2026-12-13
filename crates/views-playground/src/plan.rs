// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The parts of the playground that need no window: the diagnostics pane's lines and the
//! chunks a replay feeds, and the pace it feeds them at.

use std::time::Duration;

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

/// A replay under way: the chunks still to feed, one per `tick` of time that passes.
pub struct Replay {
    chunks: std::vec::IntoIter<String>,
    tick: Duration,
    waited: Duration,
}

impl Replay {
    /// Feed `src` from empty, `per_tick` characters every `tick`.
    pub fn new(src: &str, per_tick: usize, tick: Duration) -> Self {
        Self::stopping(src, per_tick, None, tick)
    }

    /// As [`Replay::new`], ending at byte `stop_at` when given.
    pub fn stopping(src: &str, per_tick: usize, stop_at: Option<usize>, tick: Duration) -> Self {
        Replay {
            chunks: replay_chunks(src, per_tick, stop_at).into_iter(),
            tick: tick.max(Duration::from_nanos(1)),
            waited: Duration::ZERO,
        }
    }

    /// Let `dt` pass: the text due by then, one chunk for every whole tick. Time short of a
    /// tick carries over to the next call.
    pub fn advance(&mut self, dt: Duration) -> String {
        self.waited += dt;
        let mut out = String::new();
        while self.waited >= self.tick {
            self.waited -= self.tick;
            match self.chunks.next() {
                Some(c) => out.push_str(&c),
                None => {
                    self.waited = Duration::ZERO;
                    break;
                }
            }
        }
        out
    }

    /// Every chunk has been fed.
    pub fn is_done(&self) -> bool {
        self.chunks.len() == 0
    }
}
