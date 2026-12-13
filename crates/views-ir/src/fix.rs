// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! A fix a diagnostic offers: a span of the source and the text to put there. It is offered
//! only where the answer is certain (one near name), so it is safe to apply unread. The fixes
//! of one report never overlap; applied from the end of the source backwards they all hold.

use serde::{Deserialize, Serialize};

use crate::{Edit, Span};

/// Replace the bytes `span` of the source with `replace`. Fields may be added.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Fix {
    pub span: Span,
    pub replace: String,
}

impl Fix {
    pub fn new(span: Span, replace: impl Into<String>) -> Self {
        Fix {
            span,
            replace: replace.into(),
        }
    }

    /// The fix as a find-and-replace edit of `src`: the text under the span, widened a
    /// character at a time on both sides until it occurs once, and the replacement with the
    /// same context. Nothing when the span is not in `src` or no widening is unique.
    pub fn as_edit(&self, src: &str) -> Option<Edit> {
        let Span { start, end } = self.span;
        if start > end || end > src.len() || !src.is_char_boundary(start) {
            return None;
        }
        src.get(start..end)?;
        let (mut a, mut b) = (start, end);
        loop {
            let find = &src[a..b];
            if !find.is_empty() && src.matches(find).count() == 1 {
                let replace = format!("{}{}{}", &src[a..start], self.replace, &src[end..b]);
                return Some(Edit::new(find, replace));
            }
            if a == 0 && b == src.len() {
                return None;
            }
            a = src[..a].char_indices().next_back().map_or(0, |(i, _)| i);
            b = src[b..].chars().next().map_or(b, |c| b + c.len_utf8());
        }
    }
}

/// `fixes` applied to `src` from the end backwards; a fix outside the source or overlapping a
/// later one is skipped.
pub fn apply_fixes(src: &str, fixes: &[Fix]) -> String {
    let mut sorted: Vec<&Fix> = fixes.iter().collect();
    sorted.sort_by_key(|f| std::cmp::Reverse((f.span.start, f.span.end)));
    let mut out = src.to_string();
    let mut limit = src.len();
    for f in sorted {
        let Span { start, end } = f.span;
        if start <= end && end <= limit && out.get(start..end).is_some() {
            out.replace_range(start..end, &f.replace);
            limit = start;
        }
    }
    out
}
