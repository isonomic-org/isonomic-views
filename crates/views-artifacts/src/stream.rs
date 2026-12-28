// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! One tool call while the model writes its input: the raw JSON so far and what can already be
//! read from it, for a live preview. See [`crate::ViewProducer::begin`].

use serde::Serialize;
use views_ir::Edit;

use crate::ToolResult;
use crate::input::MAX_TITLE;
use crate::partial::{Event, Scanner, Slot};
use crate::spec::CREATE;

/// Where a streamed call is. More states may be added.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum CallState {
    /// The model is still writing the input.
    #[default]
    Streaming,
    /// The call ran; its result says what was stored.
    Finished,
    /// The call was stopped before it finished. Nothing was stored: a new view's preview goes
    /// away, a changed view shows its newest stored version.
    Cancelled,
}

/// What one piece of input added. Fields may be added.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Progress {
    /// Source text of a `view_create` decoded from this piece: append it to the preview
    /// (`Artifact::append`, `ViewPane::append`). It only ever grows the source.
    pub appended: String,
    /// The title changed.
    pub title: bool,
    /// An edit of a `view_update` became whole, or the replacement being written grew: the
    /// preview's source changed ([`crate::ViewProducer::preview`]).
    pub edits: bool,
}

/// What to draw for a streamed call now. Fields may be added.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[non_exhaustive]
pub struct Preview {
    pub state: CallState,
    /// The view's id: for an update once its id is read and known, for a create once stored.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The stored version the preview shows or builds on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<u64>,
    /// One line, at most [`MAX_TITLE`] characters; empty until some of it arrived.
    pub title: String,
    /// The source to draw. Any prefix draws; it is empty for a cancelled create.
    pub source: String,
}

#[derive(Clone, Debug, Default)]
struct Text {
    text: String,
    done: bool,
}

#[derive(Clone, Debug, Default)]
struct PartEdit {
    find: Text,
    replace: Text,
}

/// A `view_create` or `view_update` call whose input is still arriving.
#[derive(Clone, Debug)]
pub struct ToolStream {
    tool: &'static str,
    raw: String,
    scanner: Scanner,
    title: Text,
    source: Text,
    id: Text,
    edits: Vec<PartEdit>,
    max_source: usize,
    pub(crate) state: CallState,
    pub(crate) result: Option<ToolResult>,
}

impl ToolStream {
    pub(crate) fn new(tool: &'static str, max_source: usize) -> ToolStream {
        ToolStream {
            tool,
            raw: String::new(),
            scanner: Scanner::default(),
            title: Text::default(),
            source: Text::default(),
            id: Text::default(),
            edits: Vec::new(),
            max_source,
            state: CallState::Streaming,
            result: None,
        }
    }

    /// The tool's name.
    pub fn tool(&self) -> &'static str {
        self.tool
    }

    pub fn state(&self) -> CallState {
        self.state
    }

    /// The input as received so far.
    pub fn raw(&self) -> &str {
        &self.raw
    }

    /// The result, once the call finished or was cancelled.
    pub fn result(&self) -> Option<&ToolResult> {
        self.result.as_ref()
    }

    /// Take the next piece of the input as the model streams it (a raw JSON fragment, any
    /// size, cut anywhere). Ignored once the call finished or was cancelled.
    pub fn push(&mut self, delta: &str) -> Progress {
        let mut p = Progress::default();
        if self.state != CallState::Streaming {
            return p;
        }
        self.raw.push_str(delta);
        let mut events = Vec::new();
        self.scanner.feed(delta, &mut |e| events.push(e));
        for e in events {
            self.take(e, &mut p);
        }
        p
    }

    fn take(&mut self, e: Event, p: &mut Progress) {
        let (slot, c) = match e {
            Event::Char(s, c) => (s, Some(c)),
            Event::End(s) => (s, None),
        };
        let max = self.max_source;
        let text = match slot {
            Slot::Title => {
                p.title = true;
                &mut self.title
            }
            Slot::Source if self.tool == CREATE => &mut self.source,
            Slot::Id => &mut self.id,
            Slot::Find(i) | Slot::Replace(i) if self.tool != CREATE => {
                if i >= self.edits.len() {
                    if i >= crate::MAX_EDITS {
                        return;
                    }
                    self.edits.resize_with(i + 1, PartEdit::default);
                }
                p.edits |= matches!(slot, Slot::Replace(_)) || c.is_none();
                let e = &mut self.edits[i];
                if matches!(slot, Slot::Find(_)) {
                    &mut e.find
                } else {
                    &mut e.replace
                }
            }
            _ => return,
        };
        match c {
            None => text.done = true,
            Some(c) if text.done || text.text.len() + c.len_utf8() > max => {}
            Some(c) => {
                text.text.push(c);
                if slot == Slot::Source {
                    p.appended.push(c);
                }
            }
        }
    }

    /// The title so far: its first line, trimmed, at most [`MAX_TITLE`] characters.
    pub fn title(&self) -> String {
        let line = self.title.text.trim_start().lines().next().unwrap_or("");
        line.trim_end().chars().take(MAX_TITLE).collect()
    }

    /// The source of a `view_create` so far.
    pub fn source(&self) -> &str {
        &self.source.text
    }

    /// The id of a `view_update`, once it is whole.
    pub fn id(&self) -> Option<&str> {
        (self.id.done && !self.id.text.is_empty()).then_some(self.id.text.as_str())
    }

    /// The edits of a `view_update` to preview: every whole edit, then the one being written
    /// once its `find` is whole, with the replacement so far.
    pub fn edits(&self) -> Vec<Edit> {
        let mut out = Vec::new();
        for e in &self.edits {
            if !e.find.done || e.find.text.is_empty() {
                break;
            }
            out.push(Edit::new(e.find.text.clone(), e.replace.text.clone()));
            if !e.replace.done {
                break;
            }
        }
        out
    }
}

/// `edits` applied to `source` in order, each where it matches exactly once (overlapping
/// matches count), stopping before the first that does not: the best preview of an update.
pub(crate) fn preview_edits(source: &str, edits: &[Edit]) -> String {
    let mut text = source.to_string();
    for e in edits {
        let Some(at) = text.find(e.find.as_str()) else {
            break;
        };
        let next = at + text[at..].chars().next().map_or(1, char::len_utf8);
        if text[next..].contains(e.find.as_str()) {
            break;
        }
        text.replace_range(at..at + e.find.len(), &e.replace);
    }
    text
}
