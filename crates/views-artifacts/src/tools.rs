// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Running the tools: decode, edit, validate, store, answer.

use serde::Serialize;
use serde_json::Value;
use views_catalog::Tier;
use views_ir::{Artifact, Diagnostic, EditError, Limits, Severity};

use crate::input::{CreateInput, InputError, UpdateInput};
use crate::spec::{CREATE, ToolSpec, UPDATE, tool_specs};
use crate::store::{ArtifactStore, StoreError};

/// How many views a conversation may hold, and how many versions each. Fields may be added.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Caps {
    pub max_views: usize,
    pub max_versions: u64,
}

impl Default for Caps {
    /// 16 views, 50 versions of each.
    fn default() -> Caps {
        Caps {
            max_views: 16,
            max_versions: 50,
        }
    }
}

impl Caps {
    pub fn with_max_views(mut self, n: usize) -> Caps {
        self.max_views = n;
        self
    }

    pub fn with_max_versions(mut self, n: u64) -> Caps {
        self.max_versions = n;
        self
    }
}

/// What a tool call answers, as the contract's result object. Serialize it for the model;
/// read `id` and `version` to draw the stored view. Fields may be added.
///
/// A view with errors is still stored and drawn as far as it is valid: `ok` is false, `id`
/// and `version` are set and `diagnostics` say what to fix. A call that stored nothing has
/// `error` set; an update that failed carries the view's unchanged `id` and `version`.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[non_exhaustive]
pub struct ToolResult {
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<u64>,
    pub catalog: &'static str,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub diagnostics: Vec<Diagnostic>,
    /// Why nothing was stored: `invalid_input`, `unknown_tool`, `unknown_artifact`,
    /// `too_many_views`, `too_many_versions`, `conflict`, `unavailable`, `cancelled`, or an edit's
    /// `not_found`, `ambiguous`, `empty`, `too_large`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<&'static str>,
    /// The input field at fault, for `invalid_input`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub field: Option<String>,
    /// The failing edit, counted from 0.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub index: Option<usize>,
    /// How many places an ambiguous edit matched.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<usize>,
    /// One sentence on what went wrong, when something did.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

impl ToolResult {
    fn stored(id: String, version: u64, diagnostics: Vec<Diagnostic>) -> ToolResult {
        ToolResult {
            ok: !has_error(&diagnostics),
            id: Some(id),
            version: Some(version),
            diagnostics,
            ..ToolResult::refused("", String::new())
        }
    }

    fn refused(error: &'static str, message: String) -> ToolResult {
        ToolResult {
            ok: false,
            id: None,
            version: None,
            catalog: views_catalog::VERSION,
            diagnostics: Vec::new(),
            error: (!error.is_empty()).then_some(error),
            field: None,
            index: None,
            count: None,
            message: (!message.is_empty()).then_some(message),
        }
    }

    /// The call was stopped before it finished; nothing was stored. An update names the view
    /// and its unchanged newest version when they are known.
    pub(crate) fn cancelled(view: Option<(String, u64)>) -> ToolResult {
        let (id, version) = view.map_or((None, None), |(i, v)| (Some(i), Some(v)));
        ToolResult {
            id,
            version,
            ..ToolResult::refused(
                "cancelled",
                "the call was stopped before it finished; nothing was stored".into(),
            )
        }
    }

    pub(crate) fn input(e: InputError) -> ToolResult {
        let message = e.to_string();
        ToolResult {
            field: Some(e.field),
            ..ToolResult::refused("invalid_input", message)
        }
    }

    fn store(e: StoreError) -> ToolResult {
        let code = match &e {
            StoreError::UnknownArtifact { .. } => "unknown_artifact",
            StoreError::Conflict { .. } => "conflict",
            _ => "unavailable",
        };
        ToolResult::refused(code, e.to_string())
    }

    fn edit(e: EditError, id: String, version: u64) -> ToolResult {
        let (code, index, count) = match e {
            EditError::NotFound { index } => ("not_found", Some(index), None),
            EditError::Ambiguous { index, count } => ("ambiguous", Some(index), Some(count)),
            EditError::Empty { index } => ("empty", Some(index), None),
            EditError::TooLarge { .. } => ("too_large", None, None),
            _ => ("unavailable", None, None),
        };
        ToolResult {
            id: Some(id),
            version: Some(version),
            index,
            count,
            ..ToolResult::refused(code, e.to_string())
        }
    }

    /// The result as the JSON object the model reads.
    pub fn to_json(&self) -> Value {
        serde_json::to_value(self).unwrap_or(Value::Null)
    }

    /// One plain sentence for a log or a reader that cannot draw the view.
    pub fn summary(&self) -> String {
        match (&self.id, self.version, self.error) {
            (Some(id), Some(v), None) => {
                let errors = self
                    .diagnostics
                    .iter()
                    .filter(|d| d.severity == Severity::Error)
                    .count();
                match errors {
                    0 => format!("Stored {id} version {v}."),
                    1 => format!("Stored {id} version {v} with 1 error."),
                    n => format!("Stored {id} version {v} with {n} errors."),
                }
            }
            _ => format!(
                "Nothing stored: {}.",
                self.message.as_deref().unwrap_or("the call failed")
            ),
        }
    }
}

fn has_error(diagnostics: &[Diagnostic]) -> bool {
    diagnostics.iter().any(|d| d.severity == Severity::Error)
}

/// The two view tools, with the limits a document must keep, the caps on the store and the
/// catalog tier a view is checked against: the conversation tier unless made otherwise.
#[derive(Clone, Debug)]
pub struct ViewTools {
    limits: Limits,
    caps: Caps,
    tier: Tier,
}

impl Default for ViewTools {
    fn default() -> ViewTools {
        ViewTools::new(Limits::default(), Caps::default())
    }
}

impl ViewTools {
    pub fn new(limits: Limits, caps: Caps) -> ViewTools {
        ViewTools {
            limits,
            caps,
            tier: Tier::Conversation,
        }
    }

    /// Check views against `tier` instead.
    pub fn with_tier(mut self, tier: Tier) -> ViewTools {
        self.tier = tier;
        self
    }

    pub fn tier(&self) -> Tier {
        self.tier
    }

    pub fn limits(&self) -> &Limits {
        &self.limits
    }

    pub fn caps(&self) -> Caps {
        self.caps
    }

    /// The specs to offer a model.
    pub fn specs(&self) -> Vec<ToolSpec> {
        tool_specs(self.limits.max_source)
    }

    /// Run the tool `name` on its JSON input.
    pub fn call(&self, store: &mut dyn ArtifactStore, name: &str, input: &Value) -> ToolResult {
        match name {
            CREATE => match CreateInput::decode(input, self.limits.max_source) {
                Ok(i) => self.create(store, &i),
                Err(e) => ToolResult::input(e),
            },
            UPDATE => match UpdateInput::decode(input, self.limits.max_source) {
                Ok(i) => self.update(store, &i),
                Err(e) => ToolResult::input(e),
            },
            _ => ToolResult::refused(
                "unknown_tool",
                format!("no tool is named {name:?}; use {CREATE} or {UPDATE}"),
            ),
        }
    }

    /// Store a new view as version 1.
    pub fn create(&self, store: &mut dyn ArtifactStore, input: &CreateInput) -> ToolResult {
        if store.list().len() >= self.caps.max_views {
            return ToolResult::refused(
                "too_many_views",
                format!(
                    "this conversation already holds {} views; change one with {UPDATE}",
                    self.caps.max_views
                ),
            );
        }
        let artifact = Artifact::create(&input.source, self.limits);
        let diagnostics = views_catalog::validate_artifact_in(&artifact, self.tier);
        match store.create(&input.title, &input.source, !has_error(&diagnostics)) {
            Ok(id) => ToolResult::stored(id, 1, diagnostics),
            Err(e) => ToolResult::store(e),
        }
    }

    /// Apply edits to the newest version and store the result as the next one.
    pub fn update(&self, store: &mut dyn ArtifactStore, input: &UpdateInput) -> ToolResult {
        let Some(latest) = store.latest(&input.id) else {
            return ToolResult::store(StoreError::UnknownArtifact {
                id: input.id.clone(),
            });
        };
        if latest.version >= self.caps.max_versions {
            return ToolResult {
                id: Some(latest.id),
                version: Some(latest.version),
                ..ToolResult::refused(
                    "too_many_versions",
                    format!(
                        "this view has {} versions, the most it may have; write a new one with {CREATE}",
                        self.caps.max_versions
                    ),
                )
            };
        }
        let mut artifact = Artifact::create(&latest.source, self.limits);
        if let Err(e) = artifact.apply_edits(&input.edits) {
            return ToolResult::edit(e, latest.id, latest.version);
        }
        let diagnostics = views_catalog::validate_artifact_in(&artifact, self.tier);
        let next = latest.version + 1;
        match store.push(
            &latest.id,
            next,
            artifact.source(),
            !has_error(&diagnostics),
        ) {
            Ok(()) => ToolResult::stored(latest.id, next, diagnostics),
            Err(e) => ToolResult::store(e),
        }
    }
}
