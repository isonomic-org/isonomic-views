// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The two tools a model calls to write a view, and the versioned store behind them.
//!
//! `view_create` stores a new view as version 1 of an artifact; `view_update` applies
//! find-and-replace edits and stores the result as the next version. Both validate the
//! document with the catalog and answer with the contract's result: `ok`, the artifact's id
//! and version, the catalog version, and diagnostics a model can act on. The full contract is
//! `docs/artifact-contract.md`.
//!
//! [`ViewProducer`] is the one entry point for whatever runs the model: the tool definitions,
//! the prompt text, a JSON-in, JSON-out handler, and the same calls streamed for a live preview
//! ([`ToolStream`]) that end finished or cancelled ([`Cancel`]).
//!
//! The crate is headless: it holds no network, file or process access. A host keeps the
//! versions wherever it likes by implementing [`ArtifactStore`]; [`MemoryStore`] keeps them
//! in memory.
//!
//! ```
//! use views_artifacts::{MemoryStore, ViewTools};
//!
//! let tools = ViewTools::default();
//! let mut store = MemoryStore::default();
//! let made = tools.call(&mut store, "view_create", &serde_json::json!({
//!     "title": "Greeting",
//!     "source": "<View version=\"0.1\"><Text>Hello</Text></View>",
//! }));
//! assert!(made.ok);
//! let id = made.id.clone().unwrap();
//! let changed = tools.call(&mut store, "view_update", &serde_json::json!({
//!     "id": id,
//!     "edits": [{ "find": "Hello", "replace": "Hello again" }],
//! }));
//! assert_eq!(changed.version, Some(2));
//! ```

mod forward;
mod input;
mod partial;
mod producer;
mod prompt;
mod spec;
mod store;
mod stream;
mod strict;
mod tools;

pub use forward::{
    Conversation, ConversationHost, MAX_ACTION_TEXT, PRESSES, SentAction, SentMessage,
};
pub use input::{CreateInput, InputError, MAX_EDITS, MAX_ID, MAX_TITLE, UpdateInput};
pub use producer::ViewProducer;
pub use prompt::{GUIDE_EXAMPLE_SOURCES, Guide, system_prompt};
pub use spec::{CREATE, ToolSpec, UPDATE, tool_specs};
pub use store::{ArtifactStore, MemoryStore, StoreError, Stored, Summary};
pub use stream::{CallState, Cancel, Preview, Progress, ToolStream};
pub use tools::{Caps, ToolResult, ViewTools};

/// The media type of a view artifact. Its body is the view's markup source.
pub const MEDIA_TYPE: &str = "application/vnd.isonomic.view";
