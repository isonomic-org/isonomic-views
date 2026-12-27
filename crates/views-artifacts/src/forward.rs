// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The host for a view written in a conversation. It draws in the conversation tier, keeps
//! every popup inside the view's pane, and forwards an action the view declares to the
//! conversation, where it becomes the reader's next message. Everything else goes to the host
//! it wraps, which denies by default.
//!
//! An action is forwarded only when the reader pressed something: a `call` the view makes by
//! itself, on a hover or after waiting for a late answer is refused, and so is a second action
//! from one press. Its values must be the ones the view declares, of the declared kinds. The
//! app, which handles the press, attaches the reader's action token to the message; nothing a
//! view does can make one.

use std::{
    cell::{Cell, RefCell},
    sync::Arc,
};

use serde::Serialize;
use serde_json::{Map, Value as Json};
use views_catalog::{ViewAction, view_actions};
use views_expr::Value;
use views_ir::{Doc, Limits};
use views_runtime::{
    DenyAll, Download, FilePick, Host, HostError, Message, OpenTarget, Reply, Request, Tier, Time,
};

use crate::Stored;

/// The event props through which a press of the reader sends an action or a message.
pub use views_runtime::PRESSES;

/// Most characters in a text value of a forwarded action.
pub const MAX_ACTION_TEXT: usize = 1000;

/// An action on its way to the conversation. Fields may be added.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[non_exhaustive]
pub struct SentAction {
    /// The view's artifact id and the version the reader pressed in.
    pub view: String,
    pub version: u64,
    /// The declared action's name.
    pub action: String,
    /// The declared values the view gave, as a JSON object.
    pub values: Json,
    /// The declared label: the sentence the reader's message shows, as if they had typed it.
    pub text: String,
    /// The reader's act that sent it ([`views_runtime::Act::serial`]).
    pub act: u64,
}

impl SentAction {
    /// The message's data block: `{ view, version, action, values }`. The visible sentence
    /// goes beside it, in [`SentAction::text`].
    pub fn to_json(&self) -> Json {
        serde_json::json!({
            "view": self.view,
            "version": self.version,
            "action": self.action,
            "values": self.values,
        })
    }
}

/// Where forwarded actions go: the app's conversation. The app is handling the reader's press
/// while `send` runs, so it mints the reader's action token for this act there, and records
/// and sends the message. Refusing is always allowed.
pub trait Conversation {
    fn send(&self, action: &SentAction) -> Result<(), HostError>;

    /// Send a message the view wrote, as the reader (the `ask` action). The default refuses;
    /// a conversation that takes them may show the message to the reader first, and should
    /// when it was built from data.
    fn ask(&self, message: &SentMessage) -> Result<(), HostError> {
        let _ = message;
        Err(HostError::Denied("a message to the conversation".into()))
    }
}

/// A message on its way to the conversation. Fields may be added.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[non_exhaustive]
pub struct SentMessage {
    /// The view's artifact id and the version the reader pressed in.
    pub view: String,
    pub version: u64,
    /// The message, as the reader's next one.
    pub text: String,
    /// The state the view attached for the model, as JSON; null when it attached none.
    pub context: Json,
    /// The reader's act that sent it ([`views_runtime::Act::serial`]).
    pub act: u64,
}

/// A conversation the app also keeps a handle to.
impl<C: Conversation + ?Sized> Conversation for std::rc::Rc<C> {
    fn send(&self, action: &SentAction) -> Result<(), HostError> {
        (**self).send(action)
    }

    fn ask(&self, message: &SentMessage) -> Result<(), HostError> {
        (**self).ask(message)
    }
}

/// The host for one view of a conversation; see the module documentation.
pub struct ConversationHost<C, H = DenyAll> {
    conversation: C,
    inner: H,
    shown: RefCell<(String, u64, Vec<ViewAction>)>,
    /// The act that last sent an action.
    sent: Cell<Option<u64>>,
}

impl<C: Conversation> ConversationHost<C> {
    /// A host for the stored version `stored`, sending to `conversation`, that denies
    /// everything else.
    pub fn new(conversation: C, stored: &Stored) -> Self {
        let host = ConversationHost {
            conversation,
            inner: DenyAll,
            shown: RefCell::new((String::new(), 0, vec![])),
            sent: Cell::new(None),
        };
        host.show(stored);
        host
    }
}

impl<C: Conversation, H: Host> ConversationHost<C, H> {
    /// The same host, with what is not a declared action going to `inner`.
    pub fn with_host<I: Host>(self, inner: I) -> ConversationHost<C, I> {
        ConversationHost {
            conversation: self.conversation,
            inner,
            shown: self.shown,
            sent: self.sent,
        }
    }

    /// The pane now shows `stored` (after `view_update`, a newer version): its actions are the
    /// ones that version declares.
    pub fn show(&self, stored: &Stored) {
        let doc = Doc::parse(&stored.source, &Limits::default());
        *self.shown.borrow_mut() = (stored.id.clone(), stored.version, view_actions(&doc));
    }

    /// The actions the shown version declares.
    pub fn actions(&self) -> Vec<ViewAction> {
        self.shown.borrow().2.clone()
    }

    fn declared(&self, name: &str) -> Option<ViewAction> {
        self.shown
            .borrow()
            .2
            .iter()
            .find(|a| a.name == name)
            .cloned()
    }

    /// Send an `ask` message: only from a press, and one action or message per press.
    fn say(&self, msg: &Message<'_>) -> Result<(), HostError> {
        let Some(act) = msg.act.filter(|a| PRESSES.contains(&a.prop)) else {
            return Err(HostError::Denied(
                "a message without a press of the reader".into(),
            ));
        };
        if self.sent.get() == Some(act.serial) {
            return Err(HostError::Denied(
                "a message: one press sends one action or message".into(),
            ));
        }
        let (view, version) = {
            let shown = self.shown.borrow();
            (shown.0.clone(), shown.1)
        };
        let sent = SentMessage {
            view,
            version,
            text: msg.text.to_string(),
            context: msg.context.map(Value::to_json).unwrap_or(Json::Null),
            act: act.serial,
        };
        self.conversation.ask(&sent)?;
        self.sent.set(Some(act.serial));
        Ok(())
    }

    fn forward(&self, req: &Request<'_>, action: &ViewAction) -> Result<Reply, HostError> {
        let name = req.name;
        let Some(act) = req.act.filter(|a| PRESSES.contains(&a.prop)) else {
            return Err(HostError::Denied(format!(
                "the action '{name}' without a press of the reader"
            )));
        };
        if self.sent.get() == Some(act.serial) {
            return Err(HostError::Denied(format!(
                "the action '{name}': one press sends one action"
            )));
        }
        let values = values(action, req.args).map_err(HostError::Failed)?;
        let (view, version) = {
            let shown = self.shown.borrow();
            (shown.0.clone(), shown.1)
        };
        let sent = SentAction {
            view,
            version,
            action: action.name.clone(),
            values,
            text: action.label.clone(),
            act: act.serial,
        };
        self.conversation.send(&sent)?;
        self.sent.set(Some(act.serial));
        Ok(Reply::Now(Value::Null))
    }
}

/// The values of a call, checked against the declaration: a record of declared names only,
/// each of its declared kind; a null value is left out.
fn values(action: &ViewAction, args: &Value) -> Result<Json, String> {
    let mut out = Map::new();
    let fields = match args {
        Value::Null => return Ok(Json::Object(out)),
        Value::Map(m) => m,
        _ => return Err(format!("the values of '{}' must be a record", action.name)),
    };
    for (field, v) in fields.iter() {
        let Some(kind) = action.kind(field) else {
            return Err(format!("'{}' declares no value '{field}'", action.name));
        };
        let fits = match (kind, v) {
            (_, Value::Null) => continue,
            ("text", Value::Str(s)) => s.chars().count() <= MAX_ACTION_TEXT,
            ("number", Value::Num(n)) => n.is_finite(),
            ("boolean", Value::Bool(_)) => true,
            _ => false,
        };
        if !fits {
            return Err(format!(
                "the value '{field}' of '{}' must be {kind}{}",
                action.name,
                if kind == "text" {
                    format!(" of at most {MAX_ACTION_TEXT} characters")
                } else {
                    String::new()
                }
            ));
        }
        out.insert(field.clone(), v.to_json());
    }
    Ok(Json::Object(out))
}

impl<C: Conversation, H: Host> Host for ConversationHost<C, H> {
    fn data(&self, name: &str) -> Result<Value, HostError> {
        self.inner.data(name)
    }

    fn query(&self, name: &str, args: &Value) -> Result<Value, HostError> {
        self.inner.query(name, args)
    }

    /// A declared action is sent only through [`Host::call_begin`], which knows the act.
    fn call(&self, name: &str, args: &Value) -> Result<Value, HostError> {
        if self.declared(name).is_some() {
            return Err(HostError::Denied(format!(
                "the action '{name}' without a press of the reader"
            )));
        }
        self.inner.call(name, args)
    }

    fn query_begin(&self, req: &Request<'_>) -> Result<Reply, HostError> {
        self.inner.query_begin(req)
    }

    fn call_begin(&self, req: &Request<'_>) -> Result<Reply, HostError> {
        match self.declared(req.name) {
            Some(action) => self.forward(req, &action),
            None => self.inner.call_begin(req),
        }
    }

    fn open(&self, target: &str) -> Result<(), HostError> {
        self.inner.open(target)
    }

    fn open_target(&self, target: &OpenTarget<'_>) -> Result<(), HostError> {
        self.inner.open_target(target)
    }

    fn image(&self, asset: &str) -> Result<Arc<[u8]>, HostError> {
        self.inner.image(asset)
    }

    fn slot(&self, name: &str) -> Result<(), HostError> {
        self.inner.slot(name)
    }

    fn notify(&self, text: &str) -> Result<(), HostError> {
        self.inner.notify(text)
    }

    fn confirm(&self, text: &str) -> Result<(), HostError> {
        self.inner.confirm(text)
    }

    fn dialog(&self, title: &str) -> Result<(), HostError> {
        self.inner.dialog(title)
    }

    fn copy(&self, text: &str) -> Result<(), HostError> {
        self.inner.copy(text)
    }

    fn download(&self, file: &Download<'_>) -> Result<(), HostError> {
        self.inner.download(file)
    }

    fn print(&self) -> Result<(), HostError> {
        self.inner.print()
    }

    /// A message goes to the conversation, never to the inner host.
    fn message(&self, msg: &Message<'_>) -> Result<(), HostError> {
        self.say(msg)
    }

    fn pick_files(&self, pick: &FilePick<'_>) -> Result<Reply, HostError> {
        self.inner.pick_files(pick)
    }

    /// Always: nothing a view in a conversation opens reaches over the window.
    fn contain_overlays(&self) -> bool {
        true
    }

    fn tier(&self) -> Tier {
        Tier::Conversation
    }

    fn time(&self) -> Option<Time> {
        self.inner.time()
    }

    fn cancel(&self, ticket: u64) {
        self.inner.cancel(ticket)
    }
}
