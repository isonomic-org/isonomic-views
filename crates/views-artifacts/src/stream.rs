// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! One tool call while the model writes its input: the raw JSON so far and what can already be
//! read from it, for a live preview. See [`crate::ViewProducer::begin`].

use serde::Serialize;
use views_ir::{Edit, apply_edits_prefix};

use crate::ToolResult;
use crate::input::MAX_TITLE;
use crate::partial::{Event, Scanner, Slot};
use crate::spec::{CREATE, max_input};
use crate::store::Stored;

/// Where a streamed call is. More states may be added.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum CallState {
    /// The model is still writing the input.
    #[default]
    Streaming,
    /// The call ran. Its result says what was stored; when it stored nothing,
    /// [`Preview::error`] says why and the preview is drawn as for a cancelled call.
    Finished,
    /// The call was stopped before it finished. Nothing was stored: a new view's preview goes
    /// away, a changed view shows its newest stored version.
    Cancelled,
}

/// Why a call was stopped before it finished. It sets the message the model reads. More
/// reasons may be added.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Cancel {
    /// The person stopped the reply: the model should not write it again unless asked.
    Stopped,
    /// The stream broke off: the model may write it again.
    Broken,
    /// The harness gave up waiting: the model may write it again, in smaller steps.
    TimedOut,
}

impl Cancel {
    pub(crate) fn message(self) -> &'static str {
        match self {
            Cancel::Stopped => "the person stopped the call before it finished; nothing was stored",
            Cancel::Broken => {
                "the call broke off before it finished; nothing was stored; write it again"
            }
            Cancel::TimedOut => {
                "the call took too long and was stopped; nothing was stored; write it again in \
                 smaller steps"
            }
        }
    }
}

/// What one piece of input added. Fields may be added.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Progress {
    /// Source text of a `view_create` decoded from this piece: append it to the preview
    /// (`Artifact::append`, `ViewPane::append`). It only ever grows the source.
    pub appended: String,
    /// The title of a `view_create` changed.
    pub title: bool,
    /// The id of a `view_update` became whole: the preview can open on that view's pane.
    pub id: bool,
    /// An edit of a `view_update` became whole, or the replacement being written grew: the
    /// preview's source changed ([`crate::ViewProducer::preview`]).
    pub edits: bool,
    /// The input passed a limit in this piece: the rest is not shown, and finishing will
    /// refuse the call. Set once per call.
    pub cut: bool,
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
    /// While streaming, the first line of the title so far, at most [`MAX_TITLE`] characters
    /// (finishing refuses a longer title or one with more lines); empty until some arrived.
    pub title: String,
    /// The source to draw. Any prefix draws; it is empty for a create that stored nothing.
    pub source: String,
    /// The input passed a limit (the source limit, or the most bytes an input may have): the
    /// rest is not shown, and finishing refuses the call. Also set while an update's edits so
    /// far make the source longer than the source limit: only its start is shown, and
    /// finishing refuses the call unless later edits shorten it.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub cut: bool,
    /// Why the call stored nothing, once finished or cancelled: the result's `error`, such as
    /// `invalid_input` or `cancelled`. The app handles it as a cancelled call.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<&'static str>,
}

#[derive(Clone, Debug, Default)]
struct Text {
    text: String,
    done: bool,
    /// It passed the source limit: the rest of it is ignored, and it never becomes whole.
    full: bool,
}

impl Text {
    /// Some of it arrived, or it is whole (and maybe empty).
    fn started(&self) -> bool {
        self.done || !self.text.is_empty()
    }
}

#[derive(Clone, Debug, Default)]
struct PartEdit {
    find: Text,
    replace: Text,
}

impl PartEdit {
    fn edit(&self) -> Edit {
        Edit::new(self.find.text.clone(), self.replace.text.clone())
    }
}

/// An update's whole edits applied to one stored version, kept so each preview only applies
/// the edit being written.
#[derive(Clone, Debug)]
struct Applied {
    id: String,
    version: u64,
    /// How many edits applied.
    whole: usize,
    /// An edit did not apply: the preview stops before it.
    stopped: bool,
    text: String,
}

/// A `view_create` or `view_update` call whose input is still arriving.
#[derive(Clone, Debug)]
pub struct ToolStream {
    tool: &'static str,
    raw: String,
    max_input: usize,
    /// The input passed [`max_input`] and was not kept.
    pub(crate) overflow: bool,
    /// Something other than whitespace followed the outer value.
    junk: bool,
    scanner: Scanner,
    title: Text,
    source: Text,
    id: Text,
    edits: Vec<PartEdit>,
    max_source: usize,
    cut: bool,
    applied: Option<Applied>,
    pub(crate) state: CallState,
    pub(crate) result: Option<ToolResult>,
}

impl ToolStream {
    pub(crate) fn new(tool: &'static str, max_source: usize) -> ToolStream {
        ToolStream {
            tool,
            raw: String::new(),
            max_input: max_input(tool, max_source),
            overflow: false,
            junk: false,
            scanner: Scanner::default(),
            title: Text::default(),
            source: Text::default(),
            id: Text::default(),
            edits: Vec::new(),
            max_source,
            cut: false,
            applied: None,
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

    /// The result, once the call finished or was cancelled.
    pub fn result(&self) -> Option<&ToolResult> {
        self.result.as_ref()
    }

    /// Take the next piece of the input as the model streams it (a raw JSON fragment, any
    /// size, cut anywhere). Ignored once the call finished or was cancelled. Memory stays
    /// bounded: input past the most bytes a call may have is dropped and refused at finish.
    pub fn push(&mut self, delta: &str) -> Progress {
        let mut p = Progress::default();
        if self.state != CallState::Streaming || self.overflow {
            return p;
        }
        if self.scanner.closed() {
            self.trailing(delta);
            return p;
        }
        if self.raw.len().saturating_add(delta.len()) > self.max_input {
            self.overflow = true;
            self.raw = String::new();
            self.mark_cut(&mut p);
            return p;
        }
        let mut events = Vec::new();
        let read = self.scanner.feed(delta, &mut |e| events.push(e));
        self.raw.push_str(&delta[..read]);
        self.trailing(&delta[read..]);
        for e in events {
            self.take(e, &mut p);
        }
        p
    }

    /// Text after the outer value closed: JSON whitespace (space, tab, CR, LF) is dropped; of anything else one
    /// character is kept, so finishing refuses it as JSON does.
    fn trailing(&mut self, rest: &str) {
        if !self.junk
            && let Some(c) = rest
                .trim_start_matches([' ', '\t', '\r', '\n'])
                .chars()
                .next()
        {
            self.junk = true;
            self.raw.push(' ');
            self.raw.push(c);
        }
    }

    fn mark_cut(&mut self, p: &mut Progress) {
        p.cut |= !self.cut;
        self.cut = true;
    }

    fn take(&mut self, e: Event, p: &mut Progress) {
        let (slot, c) = match e {
            Event::Char(s, c) => (s, Some(c)),
            Event::End(s) => (s, None),
        };
        let create = self.tool == CREATE;
        let text = match slot {
            Slot::Title if create => &mut self.title,
            Slot::Source if create => &mut self.source,
            Slot::Id if !create => &mut self.id,
            Slot::Find(i) | Slot::Replace(i) if !create => {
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
            None if text.done || text.full => {}
            None => {
                text.done = true;
                p.id |= slot == Slot::Id && !text.text.is_empty();
            }
            Some(_) if text.done || text.full => {}
            Some(c) if text.text.len() + c.len_utf8() > self.max_source => {
                text.full = true;
                self.mark_cut(p);
            }
            Some(c) => {
                text.text.push(c);
                match slot {
                    Slot::Source => p.appended.push(c),
                    Slot::Title => p.title = true,
                    _ => {}
                }
            }
        }
    }

    /// The input as kept so far.
    pub(crate) fn raw(&self) -> &str {
        &self.raw
    }

    /// Whether the input passed a limit.
    pub(crate) fn cut(&self) -> bool {
        self.cut
    }

    /// The title so far: its first line, trimmed, at most [`MAX_TITLE`] characters.
    pub(crate) fn title(&self) -> String {
        let line = self.title.text.trim_start().lines().next().unwrap_or("");
        line.trim_end().chars().take(MAX_TITLE).collect()
    }

    /// The source of a `view_create` so far.
    pub(crate) fn source(&self) -> &str {
        &self.source.text
    }

    /// The id of a `view_update`, once it is whole.
    pub(crate) fn id(&self) -> Option<&str> {
        (self.id.done && !self.id.text.is_empty()).then_some(self.id.text.as_str())
    }

    /// `latest` with the edits read so far applied in order, as far as they apply: every
    /// whole edit, then the one being written once its `find` is whole and its replacement
    /// has begun. Whole edits are applied once per stored version.
    pub(crate) fn edited(&mut self, latest: Stored) -> String {
        let a = match self.applied.take() {
            Some(a) if a.id == latest.id && a.version == latest.version => a,
            _ => Applied {
                id: latest.id,
                version: latest.version,
                whole: 0,
                stopped: false,
                text: latest.source,
            },
        };
        let a = self.applied.insert(a);
        while !a.stopped
            && let Some(e) = self.edits.get(a.whole)
            && e.find.done
            && e.replace.done
        {
            let (text, n) = apply_edits_prefix(&a.text, &[e.edit()]);
            a.stopped = n == 0;
            a.text = text;
            a.whole += n;
        }
        match self.edits.get(a.whole) {
            Some(e) if !a.stopped && e.find.done && e.replace.started() => {
                apply_edits_prefix(&a.text, &[e.edit()]).0
            }
            _ => a.text.clone(),
        }
    }
}
