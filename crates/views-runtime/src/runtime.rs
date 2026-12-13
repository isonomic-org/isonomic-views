// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! State scopes, bindings and the reactive cache.

use std::{
    cell::{Cell, RefCell},
    collections::{BTreeMap, BTreeSet},
    hash::Hash,
    rc::Rc,
};

use views_expr::{self as expr, Expr, Value};
use views_ir::{Diagnostic, Doc, Limits, NodeId, Severity};

use crate::{Host, SharedHandle};
use env::Env;

mod env;
mod fit;
mod memo;
mod patch;
mod paths;
mod reload;
mod rows;
mod runs;
mod size;
mod start;
mod text;
mod watch;

pub use fit::cut_text;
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
    /// Where the item was found, so a write can find it again after the list changed.
    row: Option<rows::Row>,
}

/// Loop variables in scope at a point of the tree.
#[derive(Clone, Debug, Default)]
pub struct Frame {
    pub inst: Inst,
    vars: Vec<Var>,
    deps: BTreeSet<String>,
    /// Stored lists the frame's items come from: only a write to the list itself or above it
    /// (a new order, an item added or removed) reaches what is cached in this frame, not a
    /// write inside one item.
    shallow: BTreeSet<String>,
    /// The source of the loops the frame is inside (their list, names and key): a value
    /// cached in one loop's row is not used once the loop's source has changed.
    ctx: u64,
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

    /// The position of each stored row this frame stands in, outermost first.
    fn positions(&self) -> Vec<usize> {
        self.vars
            .iter()
            .filter_map(|v| v.row.as_ref().map(|r| r.index))
            .collect()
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
    pub(crate) deps: BTreeSet<String>,
}

struct Cached {
    src: String,
    ctx: u64,
    value: Value,
    deps: BTreeSet<String>,
    shallow: BTreeSet<String>,
    /// The positions of the stored rows the entry was evaluated in (see `Frame::positions`).
    rows: Vec<usize>,
}

/// A cached value's place within its node: the prop and the instance.
type Key = (String, Inst);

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
    parsed: RefCell<memo::ByNode<String, Rc<Parsed>>>,
    cache: RefCell<memo::ByNode<Key, Cached>>,
    seen_version: Cell<u64>,
    evals: Cell<u64>,
    /// Nodes and table entries document updates looked at (see `doc_work`).
    work: Cell<u64>,
    /// Times `apply` took the whole map because its patches did not fit.
    fallbacks: Cell<u64>,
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
    /// The last action stored a text cut to the text limit (see `fit.rs`).
    pub(crate) text_cut: Cell<bool>,
    /// The last action was skipped by a rate cap.
    pub(crate) rate_hit: Cell<bool>,
    pub(crate) rate: RefCell<crate::rate::Rate>,
    /// The limit the last failed evaluation ran into, if any.
    last_limit: Cell<Option<views_ir::LimitKind>>,
}

type ImageBytes = std::sync::Arc<[u8]>;

/// An error drawn over a node's whole span follows the node when its span changes: a node
/// still streaming in grows, and an edit before it moves it. `spans`: node, old, new.
pub(crate) fn follow_spans(
    errors: &mut BTreeMap<(NodeId, String), Diagnostic>,
    spans: &[(NodeId, views_ir::Span, views_ir::Span)],
) {
    for (id, was, now) in spans {
        let at = errors.range_mut((*id, String::new())..);
        for (_, d) in at.take_while(|((n, _), _)| n == id) {
            if d.span == Some(*was) {
                d.span = Some(*now);
            }
        }
    }
}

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
            parsed: RefCell::default(),
            cache: RefCell::default(),
            seen_version: Cell::new(0),
            evals: Cell::new(0),
            work: Cell::new(0),
            fallbacks: Cell::new(0),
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
            text_cut: Cell::new(false),
            rate_hit: Cell::new(false),
            rate: RefCell::default(),
            last_limit: Cell::new(None),
        };
        let mut rt = rt;
        rt.set_doc(doc);
        rt
    }

    /// Replace the document (after streaming or an edit). State is kept; new defaults are
    /// added; cached values whose source changed are recomputed on next use. This looks at
    /// the whole map; [`Runtime::apply`] does the same for the nodes a change touched only.
    pub fn set_doc(&mut self, doc: Doc) {
        let old = std::mem::replace(&mut self.doc, doc);
        {
            let mut errors = self.errors.borrow_mut();
            let spans: Vec<_> = (errors.keys().map(|k| k.0))
                .filter_map(|id| {
                    Some((id, old.nodes.get(&id)?.span, self.doc.nodes.get(&id)?.span))
                })
                .filter(|(_, was, now)| was != now)
                .collect();
            follow_spans(&mut errors, &spans);
        }
        self.count(self.errors.borrow().len() + self.dup_keys.borrow().len());
        // Diagnostics of the view as a whole (a denied data name) sit on node 0 and stay.
        self.errors.borrow_mut().retain(|(id, prop), d| {
            *id == 0 || (self.doc.nodes.contains_key(id) && !self.formula_gone(*id, prop, d))
        });
        self.recheck_action_syntax(None);
        self.end_orphaned();
        self.dup_keys
            .borrow_mut()
            .retain(|id, _| self.doc.nodes.contains_key(id));
        let removed: BTreeSet<NodeId> = {
            let (parsed, cache) = (self.parsed.borrow(), self.cache.borrow());
            self.count(parsed.len() + cache.len());
            (parsed.nodes().chain(cache.nodes()))
                .filter(|id| !self.doc.nodes.contains_key(id))
                .collect()
        };
        self.forget(&removed);
        self.merge_starts();
        self.fetch_data(None);
        self.sync();
    }

    /// True when `d` is the error of a formula that node `id` no longer has under `prop`:
    /// an edit took the prop away or made it literal text, or a cut left it unwritten.
    pub(crate) fn formula_gone(&self, id: NodeId, prop: &str, d: &Diagnostic) -> bool {
        matches!(d.code.as_str(), "expr-syntax" | "expr-eval")
            && self
                .doc
                .nodes
                .get(&id)
                .is_none_or(|n| !n.bindings.contains_key(prop))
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
    #[doc(hidden)]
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
        if let Some(p) = self.parsed.borrow().get(id, prop)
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
        self.parsed
            .borrow_mut()
            .insert(id, prop.to_string(), p.clone());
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
        let key: Key = (prop.to_string(), frame.inst.clone());
        let rows = frame.positions();
        // A keyed row keeps its instance when it moves, but what it read was read at its old
        // position: an entry made at another position is not used.
        if let Some(c) = self.cache.borrow().get(id, &key)
            && c.src == p.src
            && c.ctx == frame.ctx
            && c.rows == rows
        {
            return c.value.clone();
        }
        let err_key = (id, prop.to_string());
        let value = match &p.expr {
            // Held back while the node streams: more input may finish the formula. Once
            // the node is complete nothing more comes, so the error is reported below.
            Err(e) if e.incomplete && !node.complete => return Value::Null,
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
                        let mut d =
                            Diagnostic::new("expr-eval", Severity::Error, format!("{prop}: {msg}"))
                                .on(node);
                        d.limit = self.last_limit.take();
                        self.errors.borrow_mut().insert(err_key, d);
                        Value::Null
                    }
                }
            }
        };
        let mut deps = self.state_deps(&p.deps, frame);
        deps.extend(frame.deps.iter().cloned());
        let shallow = frame.shallow.clone();
        let mut cache = self.cache.borrow_mut();
        if cache.len() > 50_000 {
            cache.clear();
        }
        cache.insert(
            id,
            key,
            Cached {
                src: p.src.clone(),
                ctx: frame.ctx,
                value: value.clone(),
                deps,
                shallow,
                rows,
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
        let lim = expr::Limits::default()
            .with_max_steps(self.limits.max_expr_steps)
            .with_max_list(self.limits.max_list)
            .with_max_text(self.limits.max_text);
        expr::evaluate(e, &env, lim).map_err(|e| {
            use views_ir::LimitKind;
            self.last_limit.set(match e.kind {
                expr::ErrorKind::Steps => Some(LimitKind::Steps),
                expr::ErrorKind::Size if e.message.contains("text") => Some(LimitKind::Text),
                expr::ErrorKind::Size => Some(LimitKind::List),
                _ => None,
            });
            e.to_string()
        })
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

    /// Drop cached values that depend on `path` (or on anything under or above it), and those
    /// whose items come from a list at or under `path`.
    pub(crate) fn invalidate(&self, path: &str) {
        self.cache.borrow_mut().retain(|c| {
            !c.deps.iter().any(|d| overlaps(d, path))
                && !c
                    .shallow
                    .iter()
                    .any(|d| overlaps(d, path) && d.len() >= path.len())
        });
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
                // Storing what is already there changes nothing, so nothing is recomputed.
                if paths::holds(&before, &path[1..], &value) {
                    return Ok(());
                }
                let next = before.with_path(&path[1..], value.clone());
                self.check_size(path, &value, &before, &next)?;
                *self.local.borrow_mut() = next;
            }
            Some("shared") => {
                // A change another viewer made since the last sync is picked up with this one.
                let missed = self.store.borrow().version() != self.seen_version.get();
                let before = self.store.borrow().get();
                if paths::holds(&before, &path[1..], &value) {
                    self.sync();
                    return Ok(());
                }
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

    /// Two-way binding: write a new value through a node's `bind` prop. A text in it longer
    /// than the text limit is cut to the limit first, and a `limit-text` warning on the node
    /// says so until its next write that needs no cut.
    pub fn write_bind(&self, id: NodeId, frame: &Frame, value: Value) -> Result<(), String> {
        let p = self.parsed(id, "bind").ok_or("this node has no bind")?;
        let e = p.expr.as_ref().map_err(|e| e.message.clone())?;
        let path = e
            .as_path()
            .ok_or("bind must name state, like shared.count")?;
        let path = self
            .resolve(&path, frame)
            .map_err(|e| e.unwrap_or_else(|| "bind must name local.* or shared.* state".into()))?;
        let (value, cut) = self.fit_text(value);
        self.text_was_cut(id, cut);
        self.set(&path, value)
    }
}

/// Paths overlap when one is a segment prefix of the other.
fn overlaps(a: &str, b: &str) -> bool {
    let (short, long) = if a.len() <= b.len() { (a, b) } else { (b, a) };
    long.starts_with(short) && (long.len() == short.len() || long.as_bytes()[short.len()] == b'.')
}
