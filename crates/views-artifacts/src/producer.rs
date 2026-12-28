// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! One entry point for whatever runs the model: the tool definitions to offer, the prompt
//! text that teaches views, a handler from a tool call's JSON to its result's JSON, and the
//! same call streamed for a live preview. Nothing here knows a model provider's wire format;
//! everything goes in and out as JSON text or `serde_json` values.

use serde_json::Value;

use crate::input::InputError;
use crate::prompt::{Guide, system_prompt};
use crate::spec::{UPDATE, max_input, tool_name};
use crate::store::ArtifactStore;
use crate::stream::{CallState, Cancel, Preview, ToolStream};
use crate::strict::{Refused, parse};
use crate::{ToolResult, ViewTools};

/// What a model harness registers to let a model write views.
///
/// ```
/// use views_artifacts::{Guide, MemoryStore, ViewProducer};
///
/// let views = ViewProducer::default();
/// let tools = views.tool_definitions(); // offer these to the model
/// let prompt = views.system_prompt(Guide::Fit(64 * 1024)); // add this to the system prompt
/// assert_eq!(tools[0]["name"], "view_create");
/// assert!(prompt.contains("view_update"));
///
/// let mut store = MemoryStore::default();
/// let input = r#"{"title": "Hi", "source": "<View version=\"0.1\"><Text>Hi</Text></View>"}"#;
/// let mut call = views.begin("view_create").unwrap();
/// for piece in input.as_bytes().chunks(7) {
///     let progress = call.push(std::str::from_utf8(piece).unwrap());
///     let _ = progress.appended; // append to the live preview
/// }
/// let result = views.finish(&mut store, &mut call);
/// assert_eq!(result.to_json()["id"], "view_1");
/// ```
#[derive(Clone, Debug, Default)]
pub struct ViewProducer {
    tools: ViewTools,
}

impl ViewProducer {
    pub fn new(tools: ViewTools) -> ViewProducer {
        ViewProducer { tools }
    }

    pub fn tools(&self) -> &ViewTools {
        &self.tools
    }

    /// The tools to offer a model, as a JSON list of `{ name, description, input_schema }`.
    /// Rename `input_schema` if the provider calls it something else.
    pub fn tool_definitions(&self) -> Value {
        serde_json::to_value(self.tools.specs()).unwrap_or(Value::Null)
    }

    /// The system-prompt text that teaches the model to write views for the tools' tier.
    pub fn system_prompt(&self, guide: Guide) -> String {
        system_prompt(self.tools.tier(), guide)
    }

    /// Run the tool `name` on its input as JSON text and answer the result as JSON text, for
    /// the model. Input that is not a JSON object is `invalid_input`; an empty input is `{}`.
    pub fn handle(&self, store: &mut dyn ArtifactStore, name: &str, input: &str) -> String {
        self.call(store, name, input).to_json().to_string()
    }

    /// [`ViewProducer::handle`], with the result as a [`ToolResult`]. An input over the most
    /// bytes a call may have, or an object that names a key twice, is `invalid_input`.
    pub fn call(&self, store: &mut dyn ArtifactStore, name: &str, input: &str) -> ToolResult {
        let Some(tool) = tool_name(name) else {
            return self.tools.call(store, name, &Value::Null);
        };
        let max = max_input(tool, self.tools.limits().max_source);
        if input.len() > max {
            return too_long(max);
        }
        let value = if input.trim().is_empty() {
            Ok(Value::Object(Default::default()))
        } else {
            parse(input)
        };
        match value {
            Ok(v) => self.tools.call(store, tool, &v),
            Err(Refused::Duplicate(field)) => {
                ToolResult::input(InputError::new(field, "named twice; give each key once"))
            }
            Err(Refused::Syntax(e)) => ToolResult::input(InputError::new(
                "",
                format!("the input is not whole JSON ({e})"),
            )),
        }
    }

    /// Start a streamed call of `name`; `None` when it is not a view tool.
    pub fn begin(&self, name: &str) -> Option<ToolStream> {
        let tool = tool_name(name)?;
        Some(ToolStream::new(tool, self.tools.limits().max_source))
    }

    /// What to draw for `call` now. It never fails: a create shows its title and source so
    /// far; an update shows the newest stored version with the edits read so far applied, as
    /// far as they apply. A finished call shows the version it stored. A call that stored
    /// nothing (cancelled, or refused at finish) has `error` set and shows nothing for a
    /// create and the newest stored version for an update.
    pub fn preview(&self, store: &dyn ArtifactStore, call: &mut ToolStream) -> Preview {
        let state = call.state();
        let cut = call.cut();
        let error = call.result().and_then(|r| r.error);
        let stored = call.result().and_then(|r| r.id.clone().zip(r.version));
        if let Some((id, version)) = stored.as_ref()
            && state == CallState::Finished
            && error.is_none()
            && let Some(s) = store.get(id, *version)
        {
            return Preview {
                state,
                id: Some(s.id),
                version: Some(s.version),
                title: s.title,
                source: s.source,
                cut,
                error,
            };
        }
        let empty = Preview {
            state,
            cut,
            error,
            ..Preview::default()
        };
        if call.tool() != UPDATE {
            if state != CallState::Streaming {
                return empty;
            }
            return Preview {
                title: call.title(),
                source: call.source().to_string(),
                ..empty
            };
        }
        let Some(latest) = call.id().and_then(|id| store.latest(id)) else {
            return empty;
        };
        let (id, version, title) = (latest.id.clone(), latest.version, latest.title.clone());
        let (source, over) = match state {
            CallState::Streaming => clip(call.edited(latest), self.tools.limits().max_source),
            _ => (latest.source, false),
        };
        Preview {
            id: Some(id),
            version: Some(version),
            title,
            source,
            cut: cut || over,
            ..empty
        }
    }

    /// The model finished writing the input: run the call on everything received and answer
    /// its result. Calling it again, or after [`ViewProducer::cancel`], answers the same
    /// result and runs nothing.
    pub fn finish(&self, store: &mut dyn ArtifactStore, call: &mut ToolStream) -> ToolResult {
        if let Some(r) = call.result() {
            return r.clone();
        }
        let r = if call.overflow {
            too_long(max_input(call.tool(), self.tools.limits().max_source))
        } else {
            self.call(store, call.tool(), call.raw())
        };
        call.state = CallState::Finished;
        call.result = Some(r.clone());
        r
    }

    /// The call was stopped before it finished, for `why`: nothing is stored, and the result
    /// for the model is `error: "cancelled"` with a message that says why, naming the view and
    /// its unchanged version for an update whose id is known. A call that already finished
    /// keeps its result.
    pub fn cancel(
        &self,
        store: &dyn ArtifactStore,
        call: &mut ToolStream,
        why: Cancel,
    ) -> ToolResult {
        if let Some(r) = call.result() {
            return r.clone();
        }
        let view = (call.tool() == UPDATE)
            .then(|| call.id().and_then(|id| store.latest(id)))
            .flatten()
            .map(|s| (s.id, s.version));
        let r = ToolResult::cancelled(view, why.message());
        call.state = CallState::Cancelled;
        call.result = Some(r.clone());
        r
    }
}

fn too_long(max: usize) -> ToolResult {
    ToolResult::input(InputError::new(
        "",
        format!("the input is over {max} bytes"),
    ))
}

/// `source` cut to at most `max` bytes on a character boundary, and whether it was cut.
fn clip(mut source: String, max: usize) -> (String, bool) {
    if source.len() <= max {
        return (source, false);
    }
    let mut end = max;
    while !source.is_char_boundary(end) {
        end -= 1;
    }
    source.truncate(end);
    (source, true)
}
