// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Hard limits. A hostile view can waste its own rectangle and nothing else.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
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
    /// Work units per expression evaluation.
    pub max_expr_steps: u64,
    /// Elements built per frame. Past it the rest of the view is skipped, the same on every
    /// machine.
    #[serde(default = "default_render_elements")]
    pub max_render_elements: usize,
    /// Rendering time per frame, in microseconds: a guard against a frame that would hold
    /// the app up. Past it the rest of the view is skipped.
    pub max_render_us: u64,
    /// Values one stored scope (`local`, or `shared`) may hold after a write, counting every
    /// list, record and item in it. A write past it is refused.
    #[serde(default = "default_state_values")]
    pub max_state_values: usize,
    /// Bytes of text and of field names one stored scope may hold after a write.
    #[serde(default = "default_state_text")]
    pub max_state_text: usize,
    /// Fields of one stored record. A write that would make a record wider is refused.
    #[serde(default = "default_record_fields")]
    pub max_record_fields: usize,
}

fn default_render_elements() -> usize {
    Limits::default().max_render_elements
}

fn default_state_values() -> usize {
    Limits::default().max_state_values
}

fn default_state_text() -> usize {
    Limits::default().max_state_text
}

fn default_record_fields() -> usize {
    Limits::default().max_record_fields
}

impl Default for Limits {
    fn default() -> Self {
        Limits {
            max_nodes: 2_000,
            max_depth: 32,
            max_source: 256 * 1024,
            max_text: 16 * 1024,
            max_list: 500,
            max_expr_steps: 100_000,
            max_render_elements: 10_000,
            max_render_us: 50_000,
            max_state_values: 50_000,
            max_state_text: 1024 * 1024,
            max_record_fields: 500,
        }
    }
}
