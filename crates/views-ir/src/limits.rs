// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Hard limits. A hostile view can waste its own rectangle and nothing else.

use serde::{Deserialize, Serialize};

/// Caps on what one view may cost. Start from [`Limits::default`] and change what is needed
/// with the `with_*` setters (`Limits::default().with_max_nodes(500)`); fields may be added.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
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

impl Limits {
    /// Nodes in the map, including text nodes.
    pub fn with_max_nodes(mut self, n: usize) -> Self {
        self.max_nodes = n;
        self
    }

    /// Element nesting below the root.
    pub fn with_max_depth(mut self, n: usize) -> Self {
        self.max_depth = n;
        self
    }

    /// Source size in bytes.
    pub fn with_max_source(mut self, n: usize) -> Self {
        self.max_source = n;
        self
    }

    /// Longest text a single text node or literal may carry, in bytes.
    pub fn with_max_text(mut self, n: usize) -> Self {
        self.max_text = n;
        self
    }

    /// Longest list an expression may build, and most items a `For` or table renders.
    pub fn with_max_list(mut self, n: usize) -> Self {
        self.max_list = n;
        self
    }

    /// Work units per expression evaluation.
    pub fn with_max_expr_steps(mut self, n: u64) -> Self {
        self.max_expr_steps = n;
        self
    }

    /// Elements built per frame.
    pub fn with_max_render_elements(mut self, n: usize) -> Self {
        self.max_render_elements = n;
        self
    }

    /// Rendering time per frame, in microseconds.
    pub fn with_max_render_us(mut self, n: u64) -> Self {
        self.max_render_us = n;
        self
    }

    /// Values one stored scope may hold after a write.
    pub fn with_max_state_values(mut self, n: usize) -> Self {
        self.max_state_values = n;
        self
    }

    /// Bytes of text and of field names one stored scope may hold after a write.
    pub fn with_max_state_text(mut self, n: usize) -> Self {
        self.max_state_text = n;
        self
    }

    /// Fields of one stored record.
    pub fn with_max_record_fields(mut self, n: usize) -> Self {
        self.max_record_fields = n;
        self
    }
}
