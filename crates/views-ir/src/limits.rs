// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Hard limits. A hostile view can waste its own rectangle and nothing else.

use serde::{Deserialize, Serialize};

/// Caps on what one view may cost, every one in this one place. Start from
/// [`Limits::default`] and change what is needed with the `with_*` setters
/// (`Limits::default().with_max_nodes(500)`); fields may be added. A stored form reads with
/// the defaults for every field it lacks and ignores fields it does not know, so a form saved
/// by an older or newer engine still reads.
///
/// Two depths are not here because they guard the stack rather than the reader: the markup
/// scanner reads at most 128 open tags and the formula parser 48 nested brackets. `max_depth`
/// is the element nesting a host lowers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct Limits {
    /// Nodes in the map, including text nodes. Extra nodes are dropped.
    pub max_nodes: usize,
    /// Element nesting below the root. Deeper subtrees are dropped.
    pub max_depth: usize,
    /// Source size in bytes. Only this much of the source is read.
    pub max_source: usize,
    /// Longest text a single text node or literal may carry, in bytes.
    pub max_text: usize,
    /// Longest list an expression may build, and most items a `For` or table renders.
    pub max_list: usize,
    /// Records one `Chart` reads from its `data`; the rest are not read, with a warning.
    /// Higher than `max_list` because a chart thins what it reads to what it can draw.
    pub max_chart_records: usize,
    /// Work units per expression evaluation.
    pub max_expr_steps: u64,
    /// Elements built per frame. Past it the rest of the view is skipped, the same on every
    /// machine.
    pub max_render_elements: usize,
    /// Rendering time per frame, in microseconds: a guard against a frame that would hold
    /// the app up. Past it the rest of the view is skipped.
    pub max_render_us: u64,
    /// Values one stored scope (`local`, or `shared`) may hold after a write, counting every
    /// list, record and item in it. A write past it is refused.
    pub max_state_values: usize,
    /// Bytes of text and of field names one stored scope may hold after a write.
    pub max_state_text: usize,
    /// Fields of one stored record. A write that would make a record wider is refused.
    pub max_record_fields: usize,
    /// Notifications one action list may show; the rest of its `notify` calls are skipped.
    pub max_notices: usize,
    /// Longest text of a notification or a question, in characters; the rest is cut.
    pub max_notice_chars: usize,
    /// Longest title or button label of a question, in characters.
    pub max_label_chars: usize,
    /// Host requests one view may have waiting for an answer at once.
    pub max_waiting: usize,
    /// Timers one view runs at once; the rest stay still.
    pub max_timers: usize,
    /// Shortest period of a `Timer`, in milliseconds; a shorter one is held to this. A floor:
    /// a value under 100 reads as 100.
    pub min_timer_ms: u64,
    /// Largest picture a host may hand over, in bytes.
    pub max_image_bytes: usize,
    /// Fields one `Form` may hold; a form with more submits nothing.
    pub max_form_fields: usize,
    /// Inline tags nested inside one another in a run of text; deeper ones read as text.
    pub max_inline_depth: usize,
    /// The window the rate caps count in, in milliseconds of host time.
    pub rate_window_ms: u64,
    /// Notifications one view may show in a rate window, from presses and timers together.
    pub max_notices_per_window: usize,
    /// Questions (`confirm`) one view may put in a rate window.
    pub max_questions_per_window: usize,
    /// Host requests (`query`, `call`, `open`) one view may start in a rate window.
    pub max_requests_per_window: usize,
}

/// The shortest timer period any host may set, in milliseconds.
pub const TIMER_FLOOR_MS: u64 = 100;

impl Default for Limits {
    fn default() -> Self {
        Limits {
            max_nodes: 2_000,
            max_depth: 32,
            max_source: 256 * 1024,
            max_text: 16 * 1024,
            max_list: 500,
            max_chart_records: 20_000,
            max_expr_steps: 100_000,
            max_render_elements: 10_000,
            max_render_us: 50_000,
            max_state_values: 50_000,
            max_state_text: 1024 * 1024,
            max_record_fields: 500,
            max_notices: 3,
            max_notice_chars: 240,
            max_label_chars: 40,
            max_waiting: 16,
            max_timers: 16,
            min_timer_ms: TIMER_FLOOR_MS,
            max_image_bytes: 8 * 1024 * 1024,
            max_form_fields: 500,
            max_inline_depth: 16,
            rate_window_ms: 10_000,
            max_notices_per_window: 6,
            max_questions_per_window: 3,
            max_requests_per_window: 20,
        }
    }
}

macro_rules! setters {
    ($($(#[$doc:meta])* $set:ident $field:ident: $t:ty;)*) => {
        impl Limits {
            $(
                $(#[$doc])*
                pub fn $set(mut self, n: $t) -> Self {
                    self.$field = n;
                    self
                }
            )*
        }
    };
}

setters! {
    /// Nodes in the map, including text nodes.
    with_max_nodes max_nodes: usize;
    /// Element nesting below the root.
    with_max_depth max_depth: usize;
    /// Source size in bytes.
    with_max_source max_source: usize;
    /// Longest text a single text node or literal may carry, in bytes.
    with_max_text max_text: usize;
    /// Longest list an expression may build, and most items a `For` or table renders.
    with_max_list max_list: usize;
    /// Records one `Chart` reads from its `data`.
    with_max_chart_records max_chart_records: usize;
    /// Work units per expression evaluation.
    with_max_expr_steps max_expr_steps: u64;
    /// Elements built per frame.
    with_max_render_elements max_render_elements: usize;
    /// Rendering time per frame, in microseconds.
    with_max_render_us max_render_us: u64;
    /// Values one stored scope may hold after a write.
    with_max_state_values max_state_values: usize;
    /// Bytes of text and of field names one stored scope may hold after a write.
    with_max_state_text max_state_text: usize;
    /// Fields of one stored record.
    with_max_record_fields max_record_fields: usize;
    /// Notifications one action list may show.
    with_max_notices max_notices: usize;
    /// Longest text of a notification or a question, in characters.
    with_max_notice_chars max_notice_chars: usize;
    /// Longest title or button label of a question, in characters.
    with_max_label_chars max_label_chars: usize;
    /// Host requests waiting for an answer at once.
    with_max_waiting max_waiting: usize;
    /// Timers one view runs at once.
    with_max_timers max_timers: usize;
    /// Shortest period of a `Timer`, in milliseconds (at least 100).
    with_min_timer_ms min_timer_ms: u64;
    /// Largest picture a host may hand over, in bytes.
    with_max_image_bytes max_image_bytes: usize;
    /// Fields one `Form` may hold.
    with_max_form_fields max_form_fields: usize;
    /// Inline tags nested in a run of text.
    with_max_inline_depth max_inline_depth: usize;
    /// The window the rate caps count in, in milliseconds.
    with_rate_window_ms rate_window_ms: u64;
    /// Notifications per rate window.
    with_max_notices_per_window max_notices_per_window: usize;
    /// Questions per rate window.
    with_max_questions_per_window max_questions_per_window: usize;
    /// Host requests per rate window.
    with_max_requests_per_window max_requests_per_window: usize;
}

impl Limits {
    /// The shortest timer period, in seconds, never under the floor of 0.1 s.
    pub fn min_timer_seconds(&self) -> f64 {
        self.min_timer_ms.max(TIMER_FLOOR_MS) as f64 / 1000.0
    }
}

/// Which limit a diagnostic reports, for a host that maps limits to its own refusals with a
/// `match` instead of reading codes or messages. More kinds may be added, so a `match` needs a
/// `_` arm.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
#[non_exhaustive]
pub enum LimitKind {
    /// `max_nodes`.
    Nodes,
    /// `max_depth`, or the scanner's own depth.
    Depth,
    /// `max_source`.
    Source,
    /// `max_text`, in a literal, a stored text or a formula's result.
    Text,
    /// `max_list`.
    List,
    /// `max_expr_steps`.
    Steps,
    /// The stored state limits.
    State,
    /// A frame's element count or time.
    Render,
    /// `max_timers`.
    Timers,
    /// A rate cap over host time.
    Rate,
}

impl LimitKind {
    /// The kind a limit code always reports, for the codes that name one kind.
    pub fn of_code(code: &str) -> Option<LimitKind> {
        Some(match code {
            "limit-nodes" => LimitKind::Nodes,
            "limit-depth" | "too-deep" => LimitKind::Depth,
            "limit-source" => LimitKind::Source,
            "limit-text" => LimitKind::Text,
            "limit-list" => LimitKind::List,
            "limit-state" => LimitKind::State,
            "limit-rate" => LimitKind::Rate,
            _ => return None,
        })
    }
}
