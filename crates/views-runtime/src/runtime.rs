// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! State scopes, bindings and the reactive cache.

use std::{
    cell::{Cell, RefCell},
    collections::{BTreeMap, BTreeSet, HashMap},
    hash::Hash,
    rc::Rc,
};

use views_expr::{self as expr, Expr, Scope, Value};
use views_ir::{Diagnostic, Doc, Limits, NodeId, Severity};

use crate::{Host, SharedHandle};

mod paths;
mod reload;
mod runs;
mod size;
mod text;

pub use runs::{INLINE_TAGS, Run, RunStyle};

/// Identifies one rendered instance of a node: empty outside `For`, one entry per
/// enclosing `For` item otherwise.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Inst(pub Vec<u64>);

#[derive(Clone, Debug)]
struct Var {
    name: String,
    value: Value,
    /// The state path this variable stands for, when it is an item of a stored list.
    source: Option<Vec<String>>,
}

/// Loop variables in scope at a point of the tree.
#[derive(Clone, Debug, Default)]
pub struct Frame {
    pub inst: Inst,
    vars: Vec<Var>,
    deps: BTreeSet<String>,
}

impl Frame {
    pub fn root() -> Frame {
        Frame::default()
    }

    pub fn var(&self, name: &str) -> Option<&Value> {
        self.vars
            .iter()
            .rev()
            .find(|v| v.name == name)
            .map(|v| &v.value)
    }

    /// The item of the innermost `For` or the row of the innermost `Table` this frame is
    /// for, whatever name it goes by; nothing at the root.
    pub fn item(&self) -> Option<&Value> {
        let at = self.vars.len().checked_sub(2)?;
        self.vars.get(at).map(|v| &v.value)
    }
}

pub(crate) struct Parsed {
    src: String,
    pub(crate) expr: Result<Expr, expr::ParseError>,
    deps: BTreeSet<String>,
}

struct Cached {
    src: String,
    value: Value,
    deps: BTreeSet<String>,
}

type Key = (NodeId, String, Inst);

/// One view's live state. Shared viewers of the same view use separate runtimes over the
/// same store.
pub struct Runtime {
    pub(crate) doc: Doc,
    pub(crate) host: Rc<dyn Host>,
    pub(crate) store: SharedHandle,
    pub(crate) limits: Limits,
    pub(crate) local: RefCell<Value>,
    pub(crate) local_init: RefCell<Value>,
    pub(crate) shared_init: RefCell<Value>,
    pub(crate) data: RefCell<BTreeMap<String, Value>>,
    parsed: RefCell<HashMap<(NodeId, String), Rc<Parsed>>>,
    cache: RefCell<HashMap<Key, Cached>>,
    seen_version: Cell<u64>,
    evals: Cell<u64>,
    pub(crate) errors: RefCell<BTreeMap<(NodeId, String), Diagnostic>>,
    /// The warning keys `checked_text` looked at since the renderer last called
    /// `keep_text_images`.
    pub(crate) checked_now: RefCell<BTreeSet<(NodeId, String)>>,
    /// For each loop, the instances (one per row of the loops around it) whose rows repeat a
    /// key, with the first key repeated.
    pub(crate) dup_keys: RefCell<BTreeMap<NodeId, BTreeMap<Inst, String>>>,
    /// The action list held by an open `confirm`.
    pub(crate) paused: RefCell<Option<crate::ask::Paused>>,
    /// Requests to the host: those waiting for an answer and what the view can read of each.
    pub(crate) requests: RefCell<crate::request::Requests>,
    /// The root's `onLoad` has run, or the root arrived without one.
    pub(crate) loaded: Cell<bool>,
    /// The action list now running was not started by the reader (see `load.rs`).
    pub(crate) unasked: Cell<bool>,
    /// The time of this frame and the timers that are shown.
    pub(crate) clock: RefCell<crate::clock::Clock>,
    /// The forms whose last submit was stopped, by a field or by having too many fields.
    pub(crate) stopped: RefCell<crate::form::Stopped>,
    /// What the host answered for each image name.
    pub(crate) images: RefCell<BTreeMap<String, Result<ImageBytes, crate::HostError>>>,
    /// The last write was refused by a limit on the size of state (see `size.rs`).
    pub(crate) over_cap: Cell<bool>,
}

type ImageBytes = std::sync::Arc<[u8]>;

pub(crate) const STATE_ROOTS: [&str; 4] = ["local", "shared", "data", "request"];

impl Runtime {
    pub fn new(doc: Doc, host: Rc<dyn Host>, store: SharedHandle, limits: Limits) -> Runtime {
        let rt = Runtime {
            doc: Doc::default(),
            host,
            store,
            limits,
            local: RefCell::new(Value::empty_map()),
            local_init: RefCell::new(Value::empty_map()),
            shared_init: RefCell::new(Value::empty_map()),
            data: RefCell::new(BTreeMap::new()),
            parsed: RefCell::new(HashMap::new()),
            cache: RefCell::new(HashMap::new()),
            seen_version: Cell::new(0),
            evals: Cell::new(0),
            errors: RefCell::new(BTreeMap::new()),
            checked_now: RefCell::new(Default::default()),
            dup_keys: RefCell::default(),
            paused: RefCell::new(None),
            requests: RefCell::default(),
            loaded: Cell::new(false),
            unasked: Cell::new(false),
            clock: RefCell::default(),
            stopped: RefCell::default(),
            images: RefCell::new(BTreeMap::new()),
            over_cap: Cell::new(false),
        };
        let mut rt = rt;
        rt.set_doc(doc);
        rt
    }

    /// Replace the document (after streaming or an edit). State is kept; new defaults are
    /// added; cached values whose source changed are recomputed on next use.
    pub fn set_doc(&mut self, doc: Doc) {
        self.doc = doc;
        // Diagnostics of the view as a whole (a denied data name) sit on node 0 and stay.
        self.errors
            .borrow_mut()
            .retain(|(id, _), _| *id == 0 || self.doc.nodes.contains_key(id));
        self.recheck_action_syntax();
        self.end_orphaned();
        self.dup_keys
            .borrow_mut()
            .retain(|id, _| self.doc.nodes.contains_key(id));
        let removed: Vec<NodeId> = self
            .parsed
            .borrow()
            .keys()
            .map(|k| k.0)
            .filter(|id| !self.doc.nodes.contains_key(id))
            .collect();
        if !removed.is_empty() {
            self.parsed
                .borrow_mut()
                .retain(|k, _| !removed.contains(&k.0));
            self.cache
                .borrow_mut()
                .retain(|k, _| !removed.contains(&k.0));
        }
        if let Some(root) = self.doc.root {
            let li = self.eval_root_init(root, "local");
            if li != *self.local_init.borrow() {
                if let Value::Map(m) = &li {
                    let mut local = self.local.borrow_mut();
                    for (k, v) in m.iter() {
                        if local.field(k).is_null() {
                            *local = local.with_path(&[k.as_str()], v.clone());
                        }
                    }
                }
                *self.local_init.borrow_mut() = li;
                self.invalidate("local");
            }
            let si = self.eval_root_init(root, "shared");
            if si != *self.shared_init.borrow() {
                self.store.borrow_mut().init(&si);
                *self.shared_init.borrow_mut() = si;
            }
        }
        self.fetch_data();
        self.sync();
    }

    fn eval_root_init(&self, root: NodeId, prop: &str) -> Value {
        match self.doc.nodes[&root].binding(prop) {
            Some(_) => match self.eval(root, prop, &Frame::root()) {
                v @ Value::Map(_) => v,
                _ => Value::empty_map(),
            },
            None => Value::empty_map(),
        }
    }

    /// Ask the host for every `data.<name>` the view reads that is not loaded yet.
    pub(crate) fn fetch_data(&self) {
        let mut names = BTreeSet::new();
        for n in self.doc.nodes.values() {
            for prop in n.bindings.keys() {
                for d in &self
                    .parsed(n.id, prop)
                    .map_or_else(BTreeSet::new, |p| p.deps.clone())
                {
                    if let Some(rest) = d.strip_prefix("data.") {
                        names.insert(rest.split('.').next().unwrap_or(rest).to_string());
                    }
                }
            }
        }
        for name in names {
            if self.data.borrow().contains_key(&name) {
                continue;
            }
            let v = match self.host.data(&name) {
                Ok(v) => v,
                Err(e) => {
                    let d = Diagnostic::new("host-denied", Severity::Warning, e.to_string());
                    self.errors
                        .borrow_mut()
                        .insert((0, format!("data.{name}")), d);
                    Value::Null
                }
            };
            self.data.borrow_mut().insert(name, v);
            self.invalidate("data");
        }
    }

    pub fn doc(&self) -> &Doc {
        &self.doc
    }

    pub fn limits(&self) -> &Limits {
        &self.limits
    }

    pub fn host(&self) -> &Rc<dyn Host> {
        &self.host
    }

    /// Pick up changes other viewers made to shared state. True if anything changed.
    pub fn sync(&self) -> bool {
        let v = self.store.borrow().version();
        if v != self.seen_version.get() {
            self.seen_version.set(v);
            self.invalidate("shared");
            true
        } else {
            false
        }
    }

    pub fn local(&self) -> Value {
        self.local.borrow().clone()
    }

    pub fn shared(&self) -> Value {
        self.store.borrow().get()
    }

    /// Number of expression evaluations so far (cache misses). For tests and the report.
    pub fn evals(&self) -> u64 {
        self.evals.get()
    }

    /// Runtime problems: expression errors and denied host requests, capped by
    /// [`views_ir::cap`] so one failure in many siblings is reported once with a count.
    pub fn diagnostics(&self) -> Vec<Diagnostic> {
        views_ir::cap(self.errors.borrow().values().cloned().collect())
    }

    /// Whether the last evaluation of `prop` on `id` failed with an error.
    pub fn failed(&self, id: NodeId, prop: &str) -> bool {
        self.errors.borrow().contains_key(&(id, prop.to_string()))
    }

    pub(crate) fn parsed(&self, id: NodeId, prop: &str) -> Option<Rc<Parsed>> {
        let src = self.doc.nodes.get(&id)?.bindings.get(prop)?;
        let key = (id, prop.to_string());
        if let Some(p) = self.parsed.borrow().get(&key)
            && p.src == *src
        {
            return Some(p.clone());
        }
        let e = if prop.starts_with("on") {
            expr::parse_seq(src).map(Expr::List)
        } else {
            expr::parse(src)
        };
        let deps = e.as_ref().map(expr::deps).unwrap_or_default();
        let p = Rc::new(Parsed {
            src: src.clone(),
            expr: e,
            deps,
        });
        self.parsed.borrow_mut().insert(key, p.clone());
        Some(p)
    }

    /// Is the prop present, as a literal or a binding?
    pub fn has(&self, id: NodeId, prop: &str) -> bool {
        self.doc.nodes.get(&id).is_some_and(|n| n.has(prop))
    }

    /// The value of a prop: literal text as a text value, a binding evaluated. Missing → null.
    pub fn eval(&self, id: NodeId, prop: &str, frame: &Frame) -> Value {
        let Some(node) = self.doc.nodes.get(&id) else {
            return Value::Null;
        };
        if let Some(lit) = node.props.get(prop) {
            return Value::str(lit);
        }
        let Some(p) = self.parsed(id, prop) else {
            return Value::Null;
        };
        let key: Key = (id, prop.to_string(), frame.inst.clone());
        if let Some(c) = self.cache.borrow().get(&key)
            && c.src == p.src
        {
            return c.value.clone();
        }
        let err_key = (id, prop.to_string());
        let value = match &p.expr {
            Err(e) if e.incomplete => Value::Null,
            Err(e) => {
                let d = Diagnostic::new(
                    "expr-syntax",
                    Severity::Error,
                    format!("{prop}: {}", e.message),
                )
                .on(node);
                self.errors.borrow_mut().insert(err_key, d);
                Value::Null
            }
            Ok(e) => {
                self.evals.set(self.evals.get() + 1);
                match self.run(e, frame, None) {
                    Ok(v) => {
                        self.errors.borrow_mut().remove(&err_key);
                        v
                    }
                    Err(msg) => {
                        let d =
                            Diagnostic::new("expr-eval", Severity::Error, format!("{prop}: {msg}"))
                                .on(node);
                        self.errors.borrow_mut().insert(err_key, d);
                        Value::Null
                    }
                }
            }
        };
        let mut deps = self.state_deps(&p.deps, frame);
        deps.extend(frame.deps.iter().cloned());
        let mut cache = self.cache.borrow_mut();
        if cache.len() > 50_000 {
            cache.clear();
        }
        cache.insert(
            key,
            Cached {
                src: p.src.clone(),
                value: value.clone(),
                deps,
            },
        );
        value
    }

    pub(crate) fn run(
        &self,
        e: &Expr,
        frame: &Frame,
        event: Option<&Value>,
    ) -> Result<Value, String> {
        let env = Env {
            rt: self,
            frame,
            event,
        };
        let lim = expr::Limits {
            max_steps: self.limits.max_expr_steps,
            max_list: self.limits.max_list,
            max_text: self.limits.max_text,
        };
        expr::evaluate(e, &env, lim).map_err(|e| e.to_string())
    }

    /// Map expression dependencies to state paths, through loop variables when they stand
    /// for stored items.
    fn state_deps(&self, deps: &BTreeSet<String>, frame: &Frame) -> BTreeSet<String> {
        let mut out = BTreeSet::new();
        for d in deps {
            let segs: Vec<&str> = d.split('.').collect();
            if segs[0] == expr::CLOCK {
                out.insert(d.clone());
            } else if let Some(var) = frame.vars.iter().rev().find(|v| v.name == segs[0]) {
                if let Some(src) = &var.source {
                    let mut p = src.clone();
                    p.extend(segs[1..].iter().map(|s| s.to_string()));
                    out.insert(p.join("."));
                }
            } else if STATE_ROOTS.contains(&segs[0]) {
                out.insert(d.clone());
            }
        }
        out
    }

    /// Drop cached values that depend on `path` (or on anything under or above it).
    pub(crate) fn invalidate(&self, path: &str) {
        self.cache
            .borrow_mut()
            .retain(|_, c| !c.deps.iter().any(|d| overlaps(d, path)));
    }

    /// Evaluate a prop in a frame without caching (used for per-item keys).
    fn eval_in(&self, id: NodeId, prop: &str, frame: &Frame) -> Value {
        match self.parsed(id, prop).as_deref().map(|p| &p.expr) {
            Some(Ok(e)) => self.run(e, frame, None).unwrap_or_default(),
            _ => self
                .doc
                .nodes
                .get(&id)
                .and_then(|n| n.prop(prop))
                .map(Value::str)
                .unwrap_or_default(),
        }
    }

    /// Turn a path written in the view into a state path: loop variables are replaced by the
    /// stored item they stand for. None if the path does not name writable state.
    pub(crate) fn resolve(&self, path: &[String], frame: &Frame) -> Option<Vec<String>> {
        let root = path.first()?;
        // A loop variable shadows a scope of the same name, as it does when read.
        let Some(var) = frame.vars.iter().rev().find(|v| &v.name == root) else {
            let scope = root == "local" || root == "shared" || root == "data";
            return scope.then(|| path.to_vec());
        };
        let mut p = var.source.clone()?;
        p.extend(path[1..].iter().cloned());
        Some(p)
    }

    /// Read state at a path (`["shared", "seats"]`).
    pub fn get(&self, path: &[String]) -> Value {
        match path.first().map(String::as_str) {
            Some("local") => self.local.borrow().at_path(&path[1..]),
            Some("shared") => self.store.borrow().get().at_path(&path[1..]),
            Some("data") => Value::map(self.data.borrow().clone()).at_path(&path[1..]),
            Some("request") => self.requests.borrow().value().at_path(&path[1..]),
            _ => Value::Null,
        }
    }

    /// Write state at a path. Only `local` and `shared` are writable.
    pub fn set(&self, path: &[String], value: Value) -> Result<(), String> {
        self.writable(path)?;
        match path.first().map(String::as_str) {
            Some("local") => {
                let before = self.local.borrow().clone();
                let next = before.with_path(&path[1..], value.clone());
                self.check_size(path, &value, &before, &next)?;
                *self.local.borrow_mut() = next;
            }
            Some("shared") => {
                // A change another viewer made since the last sync is picked up with this one.
                let missed = self.store.borrow().version() != self.seen_version.get();
                let before = self.store.borrow().get();
                let next = before.with_path(&path[1..], value.clone());
                self.check_size(path, &value, &before, &next)?;
                self.store.borrow_mut().set(&path[1..], value);
                self.seen_version.set(self.store.borrow().version());
                if missed {
                    self.invalidate("shared");
                }
            }
            _ => {
                return Err(format!(
                    "'{}' is not writable state; use local.* or shared.*",
                    path.join(".")
                ));
            }
        }
        self.invalidate(&path.join("."));
        Ok(())
    }

    /// Two-way binding: write a new value through a node's `bind` prop.
    pub fn write_bind(&self, id: NodeId, frame: &Frame, value: Value) -> Result<(), String> {
        let p = self.parsed(id, "bind").ok_or("this node has no bind")?;
        let e = p.expr.as_ref().map_err(|e| e.message.clone())?;
        let path = e
            .as_path()
            .ok_or("bind must name state, like shared.count")?;
        let path = self
            .resolve(&path, frame)
            .ok_or("bind must name local.* or shared.* state")?;
        self.set(&path, value)
    }
}

/// Paths overlap when one is a segment prefix of the other.
fn overlaps(a: &str, b: &str) -> bool {
    let (short, long) = if a.len() <= b.len() { (a, b) } else { (b, a) };
    long.starts_with(short) && (long.len() == short.len() || long.as_bytes()[short.len()] == b'.')
}

struct Env<'a> {
    rt: &'a Runtime,
    frame: &'a Frame,
    event: Option<&'a Value>,
}

impl Scope for Env<'_> {
    fn lookup(&self, name: &str) -> Option<Value> {
        // Only the host gives the time: a loop variable cannot stand in for the clock.
        if name == expr::CLOCK {
            return self.rt.clock.borrow().value();
        }
        if let Some(v) = self.frame.var(name) {
            return Some(v.clone());
        }
        match name {
            "local" => Some(self.rt.local.borrow().clone()),
            "shared" => Some(self.rt.store.borrow().get()),
            "data" => Some(Value::map(self.rt.data.borrow().clone())),
            "request" => Some(self.rt.requests.borrow().value()),
            "event" => self.event.cloned(),
            _ => None,
        }
    }
}
