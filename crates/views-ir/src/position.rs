// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Line and column of a byte offset, for showing a diagnostic to a person or a model.

use serde::{Deserialize, Serialize};

use crate::Diagnostic;

/// A place in the source: 1-based line, 1-based column counted in characters.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Position {
    pub line: usize,
    pub column: usize,
}

/// The line and column of byte `offset` in `src`.
///
/// A line ends at `\n`, at `\r\n` (one break) or at a `\r` alone. Columns count characters,
/// not bytes, so `é` and `😀` are one column each. An offset past the end is the end; one
/// inside a character is that character; one between the `\r` and the `\n` of a break is the
/// `\r`. Never panics. The same as [`crate::markup::line_col`].
pub fn position(src: &str, offset: usize) -> Position {
    let (line, column) = crate::markup::line_col(src, offset);
    Position { line, column }
}

impl Diagnostic {
    /// Where the diagnostic starts in `src`, the source it was reported on. None without a
    /// span.
    pub fn position(&self, src: &str) -> Option<Position> {
        self.span.map(|s| position(src, s.start))
    }

    /// Where the diagnostic ends in `src`. None without a span.
    pub fn end_position(&self, src: &str) -> Option<Position> {
        self.span.map(|s| position(src, s.end))
    }
}
