// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The state of `query` and `call` requests. A host may answer a request later; until it
//! does the request is pending and the actions after it wait. A view reads the state of the
//! latest request of each name in the read-only `request` scope: `request.orders.pending`
//! and `request.orders.error`.

use std::collections::BTreeMap;

use views_expr::{Expr, Value};
use views_ir::{Diagnostic, NodeId, Severity};

use crate::{Effect, Frame, HostError, Runtime};

/// Most requests a view may have waiting for an answer; one more fails at once.
pub const MAX_WAITING: usize = 16;

/// A request as the host receives it. `ticket` names it when the answer comes later.
/// Fields may be added; [`Request::new`] makes one, for a host's own tests.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub struct Request<'a> {
    pub ticket: u64,
    pub name: &'a str,
    pub args: &'a Value,
    /// The reader's act that made the request. `None` when the view made it by itself (on
    /// load, from a timer) or after waiting for a host's late answer: the act is over.
    pub act: Option<crate::Act<'a>>,
}

impl<'a> Request<'a> {
    pub fn new(ticket: u64, name: &'a str, args: &'a Value) -> Self {
        Request {
            ticket,
            name,
            args,
            act: None,
        }
    }

    /// The same request, made by this act of the reader.
    pub fn by(mut self, act: crate::Act<'a>) -> Self {
        self.act = Some(act);
        self
    }
}

/// What a host says to a request it accepts. More replies may be added, so a `match` needs
/// a `_` arm.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum Reply {
    /// The answer.
    Now(Value),
    /// The answer comes later, through [`Runtime::settle`] with the request's ticket.
    /// Settle after returning, never from inside the request: the runtime starts to wait
    /// only once it has this reply.
    Later,
}

/// A request without its answer, and the actions that wait for it.
pub(crate) struct Waiting {
    pub ticket: u64,
    /// `query` or `call`.
    pub kind: &'static str,
    pub name: String,
    pub into: Option<Vec<String>>,
    /// The node whose action list started the request. `request` leaves it `None` and
    /// `hold` sets it before that list returns, so a request waiting between frames always
    /// has one (also when it is the last action of its list).
    pub id: Option<NodeId>,
    pub prop: String,
    pub frame: Frame,
    pub event: Value,
    pub rest: Vec<Expr>,
    /// The list was not started by the reader, and neither is what runs after the answer.
    pub unasked: bool,
    /// The time of the frame in which the request started; if that frame had none, the
    /// first tick that has a time fills it in.
    pub started: Option<f64>,
}

/// What the view can read about the latest request of one name, of either kind, and the
/// ticket of that request: the end of an older one of the name changes nothing.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Seen {
    pub ticket: u64,
    pub pending: bool,
    pub error: Option<String>,
}

#[derive(Default)]
pub(crate) struct Requests {
    pub next: u64,
    pub waiting: Vec<Waiting>,
    /// `FileInput` picks the host took for later: the node and its loop instance.
    pub picks: BTreeMap<u64, (NodeId, Frame)>,
    pub seen: BTreeMap<String, Seen>,
    /// Seconds of host time after which a waiting request fails; none by default.
    pub timeout: Option<f64>,
    /// The reader's act now running, and how many acts there were (see `act.rs`).
    pub act: Option<(u64, String)>,
    pub acts: u64,
}

impl Requests {
    /// The `request` scope as a value: `{ name: { pending, error } }`.
    pub fn value(&self) -> Value {
        Value::map(
            self.seen
                .iter()
                .map(|(name, s)| {
                    let mut m = BTreeMap::new();
                    m.insert("pending".to_string(), Value::Bool(s.pending));
                    m.insert(
                        "error".to_string(),
                        s.error.as_deref().map(Value::str).unwrap_or_default(),
                    );
                    (name.clone(), Value::map(m))
                })
                .collect(),
        )
    }
}

impl Runtime {
    /// Note where request `ticket` of `name` stands, unless a newer request of that name
    /// started since. Only bindings that read this name (or the whole scope) are computed
    /// again, and only when what they read changed.
    pub(crate) fn note_request(
        &self,
        name: &str,
        ticket: u64,
        pending: bool,
        error: Option<String>,
    ) {
        let changed = {
            let mut r = self.requests.borrow_mut();
            let was = r.seen.get(name);
            if was.is_some_and(|s| s.ticket > ticket) {
                return;
            }
            let same = was.is_some_and(|s| s.pending == pending && s.error == error);
            r.seen.insert(
                name.to_string(),
                Seen {
                    ticket,
                    pending,
                    error,
                },
            );
            !same
        };
        // A binding records `request.NAME` for `request.NAME...` and `request["NAME"]`
        // alike, and `request` when it reads the whole scope; both overlap this path.
        if changed {
            self.invalidate(&format!("request.{name}"));
        }
    }

    /// Run a `query` or `call` action: ask the host, and store an answer that came at once.
    pub(crate) fn request(
        &self,
        kind: &'static str,
        name: &str,
        args: &Value,
        into: Option<Vec<String>>,
    ) -> Result<Effect, String> {
        let ticket = {
            let mut r = self.requests.borrow_mut();
            r.next += 1;
            r.next
        };
        let act = self.act();
        let req = Request {
            ticket,
            name,
            args,
            act: act
                .as_ref()
                .map(|(serial, prop)| crate::Act::new(*serial, prop)),
        };
        let reply = if kind == "query" {
            self.host.query_begin(&req)
        } else {
            self.host.call_begin(&req)
        };
        let label = format!("{kind} {name}");
        // A newer request of the same name replaces one still waiting: the old answer, when
        // it comes, is dropped, and so are the actions that waited for it. The host hears
        // the old ticket through `Host::cancel`.
        self.end_waiting(|w| w.kind == kind && w.name == name);
        let failed = |message: String| {
            self.note_request(name, ticket, false, Some(message.clone()));
            Ok(Effect::Host {
                request: label.clone(),
                ok: false,
                message: Some(message),
            })
        };
        match reply {
            Ok(Reply::Now(v)) => {
                // An answer that cannot be stored fails the request as a later one does:
                // the error is noted, the effect is a failed request and the list stops.
                if let Some(p) = into
                    && let Err(e) = self.set(&p, v)
                {
                    return failed(e);
                }
                self.note_request(name, ticket, false, None);
                Ok(Effect::Host {
                    request: label,
                    ok: true,
                    message: None,
                })
            }
            Ok(Reply::Later) => {
                if self.requests.borrow().waiting.len() >= self.limits.max_waiting {
                    // The host took the request, so it hears that nothing will wait for it.
                    self.host.cancel(ticket);
                    return failed("too many requests are waiting for an answer".into());
                }
                self.requests.borrow_mut().waiting.push(Waiting {
                    ticket,
                    kind,
                    name: name.to_string(),
                    into,
                    id: None,
                    prop: String::new(),
                    frame: Frame::root(),
                    event: Value::Null,
                    rest: vec![],
                    unasked: self.unasked.get(),
                    started: self.clock.borrow().seconds(),
                });
                self.note_request(name, ticket, true, None);
                Ok(Effect::Waiting {
                    request: label,
                    ticket,
                })
            }
            Err(e) => failed(e.to_string()),
        }
    }

    /// Give a waiting request the actions that come after it, to run when it is answered.
    pub(crate) fn hold(
        &self,
        ticket: u64,
        id: NodeId,
        prop: &str,
        frame: &Frame,
        event: &Value,
        rest: &[Expr],
    ) {
        if let Some(w) = self
            .requests
            .borrow_mut()
            .waiting
            .iter_mut()
            .find(|w| w.ticket == ticket)
        {
            w.id = Some(id);
            w.prop = prop.to_string();
            w.frame = frame.clone();
            w.event = event.clone();
            w.rest = rest.to_vec();
        }
    }

    /// The requests that wait for an answer: ticket, and `query name` or `call name`.
    pub fn waiting(&self) -> Vec<(u64, String)> {
        self.requests
            .borrow()
            .waiting
            .iter()
            .map(|w| (w.ticket, format!("{} {}", w.kind, w.name)))
            .collect()
    }

    /// The host's answer to a request it took for later. A value is stored where the action
    /// said and the actions after it run; a failure is recorded and drops them. An unknown
    /// ticket (answered already, replaced by a newer request of the same name, timed out or
    /// cancelled) does nothing.
    pub fn settle(&self, ticket: u64, answer: Result<Value, HostError>) -> Vec<Effect> {
        let w = {
            let mut r = self.requests.borrow_mut();
            let Some(ix) = r.waiting.iter().position(|w| w.ticket == ticket) else {
                return vec![];
            };
            r.waiting.remove(ix)
        };
        let label = format!("{} {}", w.kind, w.name);
        self.over_cap.set(false);
        let stored = answer
            .map_err(|e| e.to_string())
            .and_then(|v| match &w.into {
                Some(p) => self.set(p, v),
                None => Ok(()),
            });
        match stored {
            Ok(()) => {
                self.note_request(&w.name, w.ticket, false, None);
                let mut out = vec![Effect::Host {
                    request: label,
                    ok: true,
                    message: None,
                }];
                if let Some(id) = w.id {
                    let _by = self.started(w.unasked);
                    // The answer came later: the act that asked is over.
                    let _act = self.acting(None);
                    out.extend(self.run_list_after(
                        id,
                        &w.prop,
                        &w.frame,
                        &w.event,
                        &w.rest,
                        Some(Ok(())),
                    ));
                }
                out
            }
            Err(message) => {
                self.note_request(&w.name, w.ticket, false, Some(message.clone()));
                if let Some(id) = w.id {
                    let code = if self.over_cap.take() {
                        "limit-state"
                    } else {
                        "action"
                    };
                    let mut d = Diagnostic::new(code, Severity::Warning, message.clone());
                    if let Some(n) = self.doc.nodes.get(&id) {
                        d = d.on(n);
                    }
                    self.errors.borrow_mut().insert((id, w.prop.clone()), d);
                }
                let mut out = vec![Effect::Host {
                    request: label,
                    ok: false,
                    message: Some(message.clone()),
                }];
                if let Some(id) = w.id {
                    let _by = self.started(w.unasked);
                    let _act = self.acting(None);
                    out.extend(self.request_ended(id, &w.prop, &w.frame, Some(Err(message))));
                }
                out
            }
        }
    }
}
