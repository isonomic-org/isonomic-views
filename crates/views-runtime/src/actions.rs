// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Declarative actions: set, toggle, append, remove, reset, and requests to the host.

use views_expr::{Expr, Value};
use views_ir::{Diagnostic, NodeId, Severity};

use crate::{
    Ask, Frame, Runtime, Tone,
    ask::{MAX_NOTICE_CHARS, MAX_NOTICES, Paused, cut},
};

/// What an action did. Returned for logging and tests.
#[derive(Clone, Debug, PartialEq)]
pub enum Effect {
    Set {
        path: String,
        value: Value,
    },
    Host {
        request: String,
        ok: bool,
        message: Option<String>,
    },
    /// Show a short notification. The host allowed it.
    Notify {
        text: String,
        tone: Tone,
    },
    /// The host took a request for later; the rest of the list waits for [`Runtime::settle`].
    Waiting {
        request: String,
        ticket: u64,
    },
    /// Put text on the reader's clipboard. The host allowed it.
    Copy(String),
    /// Ask the reader; the rest of the list waits for [`Runtime::answer`].
    Confirm(Ask),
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
        "open",
        "open(target)",
        "Ask the host to open something (a document, a record, a link).",
    ),
    (
        "notify",
        "notify(text, tone?)",
        "Show a short notification. Tones: info, success, warning, danger.",
    ),
    (
        "copy",
        "copy(text)",
        "Put the text on the reader's clipboard, if the host allows it.",
    ),
    (
        "confirm",
        "confirm(text | {title, text, ok, cancel, tone})",
        "Ask the reader first; the actions after it run only if they agree.",
    ),
];

impl Runtime {
    /// Run the action list in event prop `prop` (`onClick`, `onChange`, ...) of `id`.
    /// `event` is available to the actions as `event`.
    pub fn dispatch(&self, id: NodeId, prop: &str, frame: &Frame, event: Value) -> Vec<Effect> {
        let _by = self.started(false);
        self.dispatch_list(id, prop, frame, event)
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
            Err(e) => return vec![Effect::Error(e.message.clone())],
        };
        self.run_list(id, prop, frame, &event, &calls)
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
        let mut out = Vec::new();
        let mut notices = 0;
        for (i, c) in calls.iter().enumerate() {
            let named = |n: &str| matches!(c, Expr::Call(name, _) if name == n);
            let asks = named("confirm");
            if named("notify") && notices >= MAX_NOTICES {
                continue;
            }
            let eff = self.action(c, frame, event);
            if let Effect::Error(msg)
            | Effect::Host {
                ok: false,
                message: Some(msg),
                ..
            } = &eff
            {
                let mut d = Diagnostic::new("action", Severity::Warning, msg.clone());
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
            // The actions after a request wait for its answer, and a failed request drops them.
            let stop = match &eff {
                Effect::Waiting { ticket, .. } => {
                    self.hold(*ticket, id, prop, frame, event, &calls[i + 1..]);
                    true
                }
                Effect::Host { ok: false, .. } => named("query") || named("call"),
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
                .ok_or("expected local.* or shared.* state")?;
            if p[0] == "data" {
                return Err("data is read-only".into());
            }
            Ok(p)
        };
        let set = |p: Vec<String>, v: Value| -> Result<Effect, String> {
            self.set(&p, v.clone())?;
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
        match name {
            "set" => set(path(0)?, val(1)?),
            "toggle" => {
                let p = path(0)?;
                let v = !self.get(&p).truthy();
                set(p, Value::Bool(v))
            }
            "append" => {
                let p = path(0)?;
                let mut l = self
                    .get(&p)
                    .as_list()
                    .map(<[Value]>::to_vec)
                    .unwrap_or_default();
                l.push(val(1)?);
                set(p, Value::list(l))
            }
            "remove" => {
                let p = path(0)?;
                let l = self
                    .get(&p)
                    .as_list()
                    .map(<[Value]>::to_vec)
                    .unwrap_or_default();
                let kept: Vec<Value> = match args.get(1) {
                    Some(f @ Expr::Lambda(..)) => {
                        let mut kept = Vec::new();
                        for it in l {
                            let wrap = Expr::Call(
                                "any".into(),
                                vec![Expr::List(vec![Expr::Lit(it.clone())]), f.clone()],
                            );
                            if !self.run(&wrap, frame, Some(event))?.truthy() {
                                kept.push(it);
                            }
                        }
                        kept
                    }
                    Some(_) => match val(1)? {
                        Value::Num(i) if i >= 0.0 => l
                            .into_iter()
                            .enumerate()
                            .filter(|(k, _)| *k as f64 != i.floor())
                            .map(|(_, v)| v)
                            .collect(),
                        other => l.into_iter().filter(|v| *v != other).collect(),
                    },
                    None => return Err("remove needs an index or a condition".into()),
                };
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
            "open" => {
                let target = val(0)?.to_text();
                match self.host.open(&target) {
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
                let text = cut(val(0)?.to_text().trim(), MAX_NOTICE_CHARS);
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
            "copy" => {
                let text = val(0)?.to_text();
                if text.is_empty() {
                    return Err("there is nothing to copy".into());
                }
                Ok(match self.host.copy(&text) {
                    Ok(()) => Effect::Copy(text),
                    Err(e) => Effect::Host {
                        request: "copy".into(),
                        ok: false,
                        message: Some(e.to_string()),
                    },
                })
            }
            "confirm" => {
                let ask = Ask::from_value(&val(0)?);
                if ask.text.is_empty() && ask.title.is_empty() {
                    return Err("there is nothing to ask".into());
                }
                if self.paused.borrow().is_some() {
                    return Err("a question is already open".into());
                }
                Ok(match self.host.confirm(&ask.text) {
                    Ok(()) => Effect::Confirm(ask),
                    Err(e) => Effect::Host {
                        request: "confirm".into(),
                        ok: false,
                        message: Some(e.to_string()),
                    },
                })
            }
            other => Err(format!("unknown action '{other}'")),
        }
    }
}
