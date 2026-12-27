// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Feedback a view asks the renderer to draw outside its own box: a short notification, and a
//! question that holds the rest of an action list until the reader answers.

use views_expr::{Expr, Value};
use views_ir::{Diagnostic, Limits, NodeId, Severity};

use crate::{Effect, Frame, Runtime};

/// Most notifications one action list may show by default (`Limits::max_notices`).
pub const MAX_NOTICES: usize = 3;
/// Longest text of a notification or a question by default (`Limits::max_notice_chars`).
pub const MAX_NOTICE_CHARS: usize = 240;
/// Longest title or button label of a question by default (`Limits::max_label_chars`).
pub const MAX_LABEL_CHARS: usize = 40;

/// How a notification or a question is coloured. More tones may be added, so a `match`
/// needs a `_` arm.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum Tone {
    #[default]
    Info,
    Success,
    Warning,
    Danger,
}

impl Tone {
    pub const NAMES: [&'static str; 4] = ["info", "success", "warning", "danger"];

    /// The tone a view named; anything else is `Info`.
    pub fn named(name: &str) -> Tone {
        match name {
            "success" => Tone::Success,
            "warning" => Tone::Warning,
            "danger" => Tone::Danger,
            _ => Tone::Info,
        }
    }
}

/// A question put to the reader by `confirm`. Fields may be added.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Ask {
    pub title: String,
    pub text: String,
    pub ok: String,
    pub cancel: String,
    pub tone: Tone,
}

impl Ask {
    /// From the argument of `confirm`: a text, or `{title, text, ok, cancel, tone}`. Buttons
    /// it does not name take the engine's words, as the host translated them.
    pub(crate) fn from_value(v: &Value, lim: &Limits, words: &crate::Words) -> Ask {
        let (ok, cancel) = (words.get("ok"), words.get("cancel"));
        let (label, text) = (lim.max_label_chars, lim.max_notice_chars);
        let field = |k: &str, max: usize, or: &str| match v.field(k) {
            Value::Null => or.to_string(),
            f => cut(f.to_text().trim(), max),
        };
        match v {
            Value::Map(_) => Ask {
                title: field("title", label, ""),
                text: field("text", text, ""),
                ok: field("ok", label, ok),
                cancel: field("cancel", label, cancel),
                tone: Tone::named(&v.field("tone").to_text()),
            },
            other => Ask {
                title: String::new(),
                text: cut(other.to_text().trim(), text),
                ok: ok.into(),
                cancel: cancel.into(),
                tone: Tone::Info,
            },
        }
    }
}

/// `text` cut to `max` characters, with an ellipsis when something was dropped.
pub(crate) fn cut(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_string();
    }
    let mut s: String = text.chars().take(max.saturating_sub(1)).collect();
    s.push('…');
    s
}

/// The rest of an action list, held while its question is open.
pub(crate) struct Paused {
    pub ask: Ask,
    pub id: NodeId,
    pub prop: String,
    pub frame: Frame,
    pub event: Value,
    pub rest: Vec<Expr>,
}

/// Who started the action list that is running: the reader, or the view by itself.
pub(crate) struct Started<'a>(&'a Runtime, bool);

impl Runtime {
    /// Mark the list about to run as started by the view itself (`unasked`) or by the reader,
    /// until the returned guard is dropped.
    pub(crate) fn started(&self, unasked: bool) -> Started<'_> {
        Started(self, self.unasked.replace(unasked))
    }
}

impl Drop for Started<'_> {
    fn drop(&mut self) {
        self.0.unasked.set(self.1);
    }
}

impl Runtime {
    /// The question that is waiting for an answer, if any.
    pub fn asking(&self) -> Option<Ask> {
        self.paused.borrow().as_ref().map(|p| p.ask.clone())
    }

    /// Answer the open question. Agreeing runs the actions that came after `confirm`, with the
    /// loop variables and the `event` they were paused with; declining drops them.
    pub fn answer(&self, agree: bool) -> Vec<Effect> {
        let Some(p) = self.paused.borrow_mut().take() else {
            return vec![];
        };
        if !agree {
            return vec![];
        }
        // The reader agreed, so what follows is theirs.
        let _by = self.started(false);
        let _act = self.acting(Some(&p.prop));
        self.step(|| {
            let mut out = self.run_list(p.id, &p.prop, &p.frame, &p.event, &p.rest);
            out.extend(self.run_watchers());
            out
        })
    }

    /// Ask the host whether the `Dialog` node `id` may open. A refusal sets its bound value
    /// back to false, so the view does not keep asking, and leaves a diagnostic on the node.
    pub fn open_dialog(&self, id: NodeId, frame: &Frame) -> bool {
        let title = self.eval(id, "title", frame).to_text();
        match self.host.dialog(&title) {
            Ok(()) => {
                // A refusal that no longer holds is not reported.
                self.errors.borrow_mut().remove(&(id, "open".to_string()));
                true
            }
            Err(e) => {
                let _ = self.write_bind(id, frame, Value::Bool(false));
                let mut d = Diagnostic::new("action", Severity::Warning, e.to_string());
                if let Some(n) = self.doc.nodes.get(&id) {
                    d = d.on(n);
                }
                self.errors.borrow_mut().insert((id, "open".to_string()), d);
                false
            }
        }
    }
}
