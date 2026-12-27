// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Declarative actions: set, toggle, append, remove, reset, and requests to the host.

use std::collections::BTreeSet;

use views_expr::{Expr, Value};
use views_ir::{Diagnostic, NodeId, Severity};

use crate::{
    Ask, Frame, Runtime, Tone,
    ask::{Paused, cut},
};

/// What an action did, in the order the actions ran. The renderer shows notifications and
/// questions; an app hears all of them (see the renderer's `ViewEvent`).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum Effect {
    /// A value was stored at a state path (`local.open`).
    Set { path: String, value: Value },
    /// A request to the host (`query name`, `call name`, `open target`): granted or not,
    /// and why not.
    Host {
        request: String,
        ok: bool,
        message: Option<String>,
    },
    /// Put this text on the clipboard. The host allowed it; the renderer writes it and says
    /// so briefly.
    Copy { text: String },
    /// Show a short notification. The host allowed it.
    Notify { text: String, tone: Tone },
    /// The host took a request for later; the rest of the list waits for [`Runtime::settle`].
    Waiting { request: String, ticket: u64 },
    /// Ask the reader; the rest of the list waits for [`Runtime::answer`].
    Confirm(Ask),
    /// Requests that stopped waiting before their answer came because `cancel(name)` ran or
    /// they timed out. Each `query name` or `call name` with its ticket; their answers, if they
    /// come, are ignored. A request whose node left the view gives no effect: it ends inside
    /// [`Runtime::set_doc`], which returns nothing, and the host hears it through
    /// `Host::cancel` alone.
    Cancelled { requests: Vec<(u64, String)> },
    /// Move the focus to the element `node` with this `key` (`focus(key)`).
    Focus { key: String, node: NodeId },
    /// Bring the element `node` with this `key` into sight (`scrollTo(key)`).
    Scroll { key: String, node: NodeId },
    /// `undo()` (`back`) or `redo()` ran; the scopes it changed, none when there was no
    /// step to take.
    Undone { back: bool, scopes: Vec<String> },
    /// An action could not run: a bad path, a bad value, an unknown name.
    Error(String),
}

/// Names a view may use in an event handler, with their signature.
pub const ACTIONS: &[(&str, &str, &str)] = &[
    ("set", "set(path, value)", "Store a value."),
    ("toggle", "toggle(path)", "Flip a true/false value."),
    (
        "append",
        "append(path, item)",
        "Add an item to the end of a list.",
    ),
    (
        "remove",
        "remove(path, index | item => condition)",
        "Remove one item by position, or every item matching a condition.",
    ),
    (
        "reset",
        "reset(path?)",
        "Restore the starting value; with no path, all local state.",
    ),
    (
        "query",
        "query(name, args?, into)",
        "Ask the host to run a named query and store the result. The actions after it wait for the answer; a failure drops them.",
    ),
    (
        "call",
        "call(name, args?, into?)",
        "Ask the host to run a named function, optionally storing the result. The actions after it wait for the answer; a failure drops them.",
    ),
    (
        "cancel",
        "cancel(name)",
        "Stop waiting for the query or call of that name; its answer is ignored and the actions after it do not run.",
    ),
    (
        "open",
        "open(target)",
        "Ask the host to open a document (doc:<id>), a record (<source>:<id>, as orders:42) or an http, https or mailto address.",
    ),
    (
        "notify",
        "notify(text, tone?)",
        "Show a short notification. Tones: info, success, warning, danger.",
    ),
    (
        "confirm",
        "confirm(text | {title, text, ok, cancel, tone})",
        "Ask the reader first; the actions after it run only if they agree.",
    ),
    (
        "focus",
        "focus(key)",
        "Move the focus to the element with this key. Only after the reader pressed something.",
    ),
    (
        "scrollTo",
        "scrollTo(key)",
        "Bring the element with this key into sight.",
    ),
    (
        "undo",
        "undo()",
        "Take back the reader's last change to local and saved state.",
    ),
    ("redo", "redo()", "Take again the change undo took back."),
    (
        "copy",
        "copy(text)",
        "Put text on the clipboard, if the host allows it. Only from a press.",
    ),
    (
        "download",
        "download(name, text)",
        "Hand a text file to the host to save; the reader chooses where. Only from a press.",
    ),
    (
        "print",
        "print()",
        "Ask the host to print the view. Only from a press.",
    ),
    (
        "ask",
        "ask(text, context?)",
        "Send a message to the conversation as the reader, with the state you attach for the model to see. The host may show it first. Only from a press.",
    ),
];

impl Runtime {
    /// Run the action list in event prop `prop` (`onClick`, `onChange`, ...) of `id`.
    /// `event` is available to the actions as `event`.
    pub fn dispatch(&self, id: NodeId, prop: &str, frame: &Frame, event: Value) -> Vec<Effect> {
        let _by = self.started(false);
        let _act = self.acting(Some(prop));
        self.step(|| {
            let mut out = self.dispatch_list(id, prop, frame, event);
            out.extend(self.run_watchers());
            out
        })
    }

    /// A link in node `id` was followed (a `Link` with `to`, a link in a `Markdown` body):
    /// `target` is opened through the host exactly as the action `open(target)` in the
    /// node's `prop` would be, with the same effects and, when the host refuses, the same
    /// `action` warning on the node. Nothing else opens a link.
    pub fn open_link(&self, id: NodeId, prop: &str, target: &str) -> Vec<Effect> {
        let _by = self.started(false);
        let call = Expr::Call("open".into(), vec![Expr::Lit(Value::Str(target.into()))]);
        self.run_list(id, prop, &Frame::root(), &Value::Null, &[call])
    }

    pub(crate) fn dispatch_list(
        &self,
        id: NodeId,
        prop: &str,
        frame: &Frame,
        event: Value,
    ) -> Vec<Effect> {
        let Some(p) = self.parsed(id, prop) else {
            return vec![];
        };
        let calls = match &p.expr {
            Ok(Expr::List(calls)) => calls.clone(),
            Ok(_) => vec![],
            Err(e) => {
                // A list that does not parse runs nothing; say why on the node.
                self.syntax_error(id, prop, &e.message);
                return vec![Effect::Error(e.message.clone())];
            }
        };
        self.run_list(id, prop, frame, &event, &calls)
    }

    fn syntax_error(&self, id: NodeId, prop: &str, message: &str) {
        if let Some(n) = self.doc.nodes.get(&id) {
            let msg = format!("{prop}: {message}");
            let d = Diagnostic::new("expr-syntax", Severity::Error, msg).on(n);
            self.errors.borrow_mut().insert((id, prop.to_string()), d);
        }
    }

    /// After a new document: a syntax error recorded for an action list goes when the list
    /// is gone or now parses, and names the new error when it fails another way, without
    /// waiting for the list to run. With `only`, the lists of those nodes: the others did not
    /// change, so what they say would not either.
    pub(crate) fn recheck_action_syntax(&self, only: Option<&BTreeSet<NodeId>>) {
        let stale: Vec<(NodeId, String)> = {
            let errors = self.errors.borrow();
            let all: Box<dyn Iterator<Item = _>> = match only {
                Some(ids) => Box::new(ids.iter().flat_map(|id| {
                    let id = *id;
                    (errors.range((id, String::new())..)).take_while(move |((n, _), _)| *n == id)
                })),
                None => Box::new(errors.iter()),
            };
            all.filter(|((_, prop), d)| d.code == "expr-syntax" && prop.starts_with("on"))
                .map(|(k, _)| k.clone())
                .collect()
        };
        for (id, prop) in stale {
            match self.parsed(id, &prop).as_deref().map(|p| &p.expr) {
                Some(Err(e)) => self.syntax_error(id, &prop, &e.message),
                _ => {
                    self.errors.borrow_mut().remove(&(id, prop));
                }
            }
        }
    }

    /// Run `calls` in order. A `confirm` holds what comes after it; a refused one drops it.
    pub(crate) fn run_list(
        &self,
        id: NodeId,
        prop: &str,
        frame: &Frame,
        event: &Value,
        calls: &[Expr],
    ) -> Vec<Effect> {
        let outer = self.at.replace(Some(id));
        let out = self.run_calls(id, prop, frame, event, calls);
        self.at.set(outer);
        out
    }

    fn run_calls(
        &self,
        id: NodeId,
        prop: &str,
        frame: &Frame,
        event: &Value,
        calls: &[Expr],
    ) -> Vec<Effect> {
        // A new run, or the rest after an answer, replaces what the last run said went wrong
        // (including a syntax error since fixed); a failure in this run puts its warning back.
        let key = (id, prop.to_string());
        if self
            .errors
            .borrow()
            .get(&key)
            .is_some_and(|d| matches!(d.code.as_str(), "action" | "expr-syntax" | "limit-text"))
        {
            self.errors.borrow_mut().remove(&key);
        }
        let mut out = Vec::new();
        let mut notices = 0;
        for (i, c) in calls.iter().enumerate() {
            let named = |n: &str| matches!(c, Expr::Call(name, _) if name == n);
            let asks = named("confirm");
            if named("notify") && notices >= self.limits.max_notices {
                continue;
            }
            self.over_cap.set(false);
            self.text_cut.set(false);
            self.rate_hit.set(false);
            let eff = self.action(c, frame, event);
            if self.text_cut.take() {
                let mut d =
                    Diagnostic::new("limit-text", Severity::Warning, self.cut_message(prop));
                if let Some(n) = self.doc.nodes.get(&id) {
                    d = d.on(n);
                }
                self.errors.borrow_mut().insert(key.clone(), d);
            }
            if let Effect::Error(msg)
            | Effect::Host {
                ok: false,
                message: Some(msg),
                ..
            } = &eff
            {
                let code = if self.over_cap.take() {
                    "limit-state"
                } else if self.rate_hit.take() {
                    "limit-rate"
                } else {
                    "action"
                };
                let mut d = Diagnostic::new(code, Severity::Warning, msg.clone());
                if let Some(n) = self.doc.nodes.get(&id) {
                    d = d.on(n);
                }
                self.errors.borrow_mut().insert((id, prop.to_string()), d);
            }
            if matches!(eff, Effect::Notify { .. }) {
                notices += 1;
            }
            if let Effect::Confirm(ask) = &eff {
                *self.paused.borrow_mut() = Some(Paused {
                    ask: ask.clone(),
                    id,
                    prop: prop.to_string(),
                    frame: frame.clone(),
                    event: event.clone(),
                    rest: calls[i + 1..].to_vec(),
                });
            }
            // The actions after a request wait for its answer, and a request that failed, at
            // the host or before it got there, drops them. Any other failure leaves a
            // diagnostic and the list goes on.
            let stop = match &eff {
                Effect::Waiting { ticket, .. } => {
                    self.hold(*ticket, id, prop, frame, event, &calls[i + 1..]);
                    true
                }
                Effect::Host { ok: false, .. } | Effect::Error(_) => {
                    named("query") || named("call")
                }
                _ => false,
            };
            out.push(eff);
            // Nothing after a question runs until it is answered, or at all if it was not put.
            if asks || stop {
                break;
            }
        }
        out
    }

    fn action(&self, call: &Expr, frame: &Frame, event: &Value) -> Effect {
        let Expr::Call(name, args) = call else {
            return Effect::Error("an action must be a call like set(local.x, 1)".into());
        };
        match self.action_inner(name, args, frame, event) {
            Ok(e) => e,
            Err(msg) => Effect::Error(format!("{name}: {msg}")),
        }
    }

    fn action_inner(
        &self,
        name: &str,
        args: &[Expr],
        frame: &Frame,
        event: &Value,
    ) -> Result<Effect, String> {
        let val = |i: usize| -> Result<Value, String> {
            args.get(i)
                .ok_or(format!("{name} needs argument {}", i + 1))
                .and_then(|e| self.run(e, frame, Some(event)))
        };
        let path = |i: usize| -> Result<Vec<String>, String> {
            let e = args.get(i).ok_or(format!("{name} needs a path"))?;
            let p = e
                .as_path()
                .ok_or("expected a state path like local.count")?;
            let p = self
                .resolve(&p, frame)
                .map_err(|e| e.unwrap_or_else(|| "expected local.* or shared.* state".into()))?;
            if p[0] == "data" {
                return Err("data is read-only".into());
            }
            self.writable(&p)?;
            Ok(p)
        };
        let set = |p: Vec<String>, v: Value| -> Result<Effect, String> {
            // No action stores a text longer than the text limit.
            let (v, cut) = self.fit_text(v);
            self.set(&p, v.clone())?;
            self.text_cut.set(self.text_cut.get() || cut);
            Ok(Effect::Set {
                path: p.join("."),
                value: v,
            })
        };
        if self.unasked.get() && matches!(name, "call" | "open") {
            return Ok(Effect::Host {
                request: name.to_string(),
                ok: false,
                message: Some(crate::load::UNASKED.into()),
            });
        }
        if let Some(message) = self.flooded(name) {
            return Ok(Effect::Host {
                request: name.to_string(),
                ok: false,
                message: Some(message),
            });
        }
        if let Some(kind) = crate::rate::Rated::of(name)
            && !(kind == crate::rate::Rated::Question && self.paused.borrow().is_some())
        {
            self.rate_take(kind)?;
        }
        self.flood_count(name);
        if let Some(msg) = crate::action_args::too_many(name, args.len()) {
            return Err(msg);
        }
        match name {
            "set" => set(path(0)?, val(1)?),
            "toggle" => {
                let p = path(0)?;
                let v = self.toggled(&p)?;
                set(p, v)
            }
            "append" => {
                let p = path(0)?;
                let mut l = self.list_at(&p)?;
                l.push(val(1)?);
                set(p, Value::list(l))
            }
            "remove" => {
                let p = path(0)?;
                let l = self.list_at(&p)?;
                let how = args.get(1).ok_or("remove needs an index or a condition")?;
                let kept = self.kept(l, how, frame, event)?;
                set(p, Value::list(kept))
            }
            "reset" => {
                if args.is_empty() {
                    let init = self.local_init.borrow().clone();
                    *self.local.borrow_mut() = init.clone();
                    self.invalidate("local");
                    return Ok(Effect::Set {
                        path: "local".into(),
                        value: init,
                    });
                }
                let p = path(0)?;
                let init = if p[0] == "local" {
                    self.local_init.borrow().at_path(&p[1..])
                } else if p[0] == "saved" {
                    self.more.saved.borrow().init.at_path(&p[1..])
                } else {
                    self.shared_init.borrow().at_path(&p[1..])
                };
                set(p, init)
            }
            "query" | "call" => {
                let req = val(0)?.to_text();
                let (call_args, into) = match (name, args.len()) {
                    ("query", 2) => (Value::Null, Some(path(1)?)),
                    ("query", 3) | ("call", 3) => (val(1)?, Some(path(2)?)),
                    ("call", 1) => (Value::Null, None),
                    ("call", 2) => (val(1)?, None),
                    _ => return Err("wrong number of arguments".into()),
                };
                self.request(
                    if name == "query" { "query" } else { "call" },
                    &req,
                    &call_args,
                    into,
                )
            }
            "cancel" => Ok(self.cancel_named(&val(0)?.to_text())),
            "open" => {
                let target = val(0)?.to_text();
                if target.trim().is_empty() {
                    return Err("there is nothing to open".into());
                }
                match self.host.open_target(&crate::OpenTarget::new(&target)) {
                    Ok(()) => Ok(Effect::Host {
                        request: format!("open {target}"),
                        ok: true,
                        message: None,
                    }),
                    Err(e) => Ok(Effect::Host {
                        request: format!("open {target}"),
                        ok: false,
                        message: Some(e.to_string()),
                    }),
                }
            }
            "notify" => {
                let text = cut(val(0)?.to_text().trim(), self.limits.max_notice_chars);
                if text.is_empty() {
                    return Err("there is nothing to say".into());
                }
                let tone = match args.get(1) {
                    Some(_) => Tone::named(&val(1)?.to_text()),
                    None => Tone::Info,
                };
                Ok(match self.host.notify(&text) {
                    Ok(()) => Effect::Notify { text, tone },
                    Err(e) => Effect::Host {
                        request: "notify".into(),
                        ok: false,
                        message: Some(e.to_string()),
                    },
                })
            }
            "confirm" => {
                let ask = Ask::from_value(&val(0)?, &self.limits);
                if ask.text.is_empty() && ask.title.is_empty() {
                    return Err("there is nothing to ask".into());
                }
                if self.paused.borrow().is_some() {
                    return Err("a question is already open".into());
                }
                // A question with only a title is shown to the host by its title.
                let shown = if ask.text.is_empty() {
                    &ask.title
                } else {
                    &ask.text
                };
                Ok(match self.host.confirm(shown) {
                    Ok(()) => Effect::Confirm(ask),
                    Err(e) => Effect::Host {
                        request: "confirm".into(),
                        ok: false,
                        message: Some(e.to_string()),
                    },
                })
            }
            other if crate::outbound::OUTBOUND.contains(&other) => {
                self.outbound(other, args, frame, event)
            }
            other => self.more_action(other, args, frame, event),
        }
    }
}
