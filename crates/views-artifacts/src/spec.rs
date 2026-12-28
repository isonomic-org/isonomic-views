// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! What a model is offered: each tool's name, description and input schema.

use serde::Serialize;
use serde_json::{Value, json};

use crate::input::{MAX_EDITS, MAX_ID, MAX_TITLE};

/// The name of the tool that writes a new view.
pub const CREATE: &str = "view_create";
/// The name of the tool that changes a view with find-and-replace edits.
pub const UPDATE: &str = "view_update";

/// A tool as a model is offered it. Names are permanent. Fields may be added.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[non_exhaustive]
pub struct ToolSpec {
    pub name: &'static str,
    pub description: &'static str,
    /// JSON Schema of the input: a closed object, every string and list bounded.
    pub input_schema: Value,
}

const CREATE_DOC: &str = "Write a view: something the person will keep, use or work on over \
several turns. `source` is one <View version=\"0.1\"> document. The result gives its id, \
version and diagnostics; fix errors with view_update. To hear the reader's choice, declare \
actions on <View> and run call(name, values) from a press.";

const UPDATE_DOC: &str = "Change a view you wrote, with find-and-replace edits applied in \
order. Each `find` must occur exactly once in the source as it stands after the earlier \
edits. All or nothing: if one edit fails, nothing changes and the result names it. Prefer \
several small edits to a rewrite; untouched parts keep their state.";

/// Both tools, with sources and edit texts of at most `max_source` bytes.
pub fn tool_specs(max_source: usize) -> Vec<ToolSpec> {
    vec![create_spec(max_source), update_spec(max_source)]
}

fn create_spec(max_source: usize) -> ToolSpec {
    ToolSpec {
        name: CREATE,
        description: CREATE_DOC,
        input_schema: json!({
            "type": "object",
            "additionalProperties": false,
            "required": ["title", "source"],
            "properties": {
                "title": {
                    "type": "string", "minLength": 1, "maxLength": MAX_TITLE,
                    "description": "What the view is, in a few words. One line."
                },
                "source": {
                    "type": "string", "minLength": 1, "maxLength": max_source,
                    "description": "The whole view document."
                }
            }
        }),
    }
}

fn update_spec(max_source: usize) -> ToolSpec {
    ToolSpec {
        name: UPDATE,
        description: UPDATE_DOC,
        input_schema: json!({
            "type": "object",
            "additionalProperties": false,
            "required": ["id", "edits"],
            "properties": {
                "id": {
                    "type": "string", "minLength": 1, "maxLength": MAX_ID,
                    "description": "The id view_create returned."
                },
                "edits": {
                    "type": "array", "minItems": 1, "maxItems": MAX_EDITS,
                    "items": {
                        "type": "object",
                        "additionalProperties": false,
                        "required": ["find", "replace"],
                        "properties": {
                            "find": {
                                "type": "string", "minLength": 1, "maxLength": max_source,
                                "description": "Exact text that occurs once, whitespace included."
                            },
                            "replace": {
                                "type": "string", "maxLength": max_source,
                                "description": "The text to put in its place."
                            }
                        }
                    }
                }
            }
        }),
    }
}

/// The view tool named `name`, if it is one.
pub(crate) fn tool_name(name: &str) -> Option<&'static str> {
    [CREATE, UPDATE].into_iter().find(|t| *t == name)
}

/// Most bytes of a tool's JSON input: six (a character escaped as `\uXXXX`) per byte of each
/// source-sized string the tool takes (one for a create, two for an update's edits together),
/// and 64 KiB for the rest.
pub(crate) fn max_input(tool: &str, max_source: usize) -> usize {
    let strings = if tool == CREATE { 1 } else { 2 };
    max_source
        .saturating_mul(6 * strings)
        .saturating_add(64 * 1024)
}
