// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Files for a `FileInput`. A press, or files dropped on it, asks the host
//! ([`Host::pick_files`](crate::Host::pick_files)), which denies by default. The host lets the
//! reader choose and answers with what was chosen, at once or later through
//! [`Runtime::files_chosen`]. The view gets a name, a size, a type and an asset handle for each
//! file, never a path or the bytes; the runtime keeps only files of the declared types and
//! under the declared size.

use std::collections::BTreeMap;

use views_expr::Value;
use views_ir::{Diagnostic, NodeId, Severity};

use crate::{Effect, Frame, HostError, Reply, Runtime, outbound::file_name};

/// Largest file a `FileInput` takes, in bytes, whatever its `maxSize` says.
pub const MAX_FILE_BYTES: u64 = 100 * 1024 * 1024;
/// Most files one `FileInput` with `multiple` keeps.
pub const MAX_FILES: usize = 20;

/// What a `FileInput` asks the host for. Fields may be added.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub struct FilePick<'a> {
    /// Names the pick when the host answers later, through [`Runtime::files_chosen`].
    pub ticket: u64,
    /// The types the view takes: extensions (`.pdf`), types (`text/csv`) or kinds
    /// (`image/*`). Empty takes any.
    pub accept: &'a [String],
    /// The largest file the view takes, in bytes.
    pub max_bytes: u64,
    /// Whether the view takes more than one file.
    pub multiple: bool,
    /// What the reader dropped on the input, as the window gave it, for the host alone; empty
    /// when the reader pressed it and the host should let them choose.
    pub dropped: &'a [String],
    /// The press or drop that asked.
    pub act: Option<crate::Act<'a>>,
}

impl Runtime {
    /// The reader pressed the `FileInput` `id` (with `dropped` empty) or dropped files on it.
    /// Asks the host; an answer that came at once is stored and `onChange` runs.
    pub fn pick_files(&self, id: NodeId, frame: &Frame, dropped: &[String]) -> Vec<Effect> {
        if !self.doc.nodes.get(&id).is_some_and(|n| n.is("FileInput"))
            || self.disabled(id, frame)
            || self.read_only(id, frame)
        {
            return vec![];
        }
        let _by = self.started(false);
        let _act = self.acting(Some(if dropped.is_empty() {
            "onClick"
        } else {
            "onDrop"
        }));
        let accept = self.accepted(id, frame);
        let max_bytes = self.max_bytes(id, frame);
        let ticket = {
            let mut r = self.requests.borrow_mut();
            r.next += 1;
            r.picks.retain(|_, (n, _)| *n != id);
            r.next
        };
        let act = self.act();
        let pick = FilePick {
            ticket,
            accept: &accept,
            max_bytes,
            multiple: self.eval(id, "multiple", frame).truthy(),
            dropped,
            act: act.as_ref().map(|(s, p)| crate::Act::new(*s, p)),
        };
        match self.host.pick_files(&pick) {
            Ok(Reply::Now(v)) => self.take_files(id, frame, v),
            Ok(_) => {
                self.requests
                    .borrow_mut()
                    .picks
                    .insert(ticket, (id, frame.clone()));
                vec![Effect::Waiting {
                    request: "files".into(),
                    ticket,
                }]
            }
            Err(e) => self.files_refused(id, e),
        }
    }

    /// The host's later answer to the pick with this ticket: the files the reader chose, as
    /// a list of `{name, size, type, asset}`, or why not. A pick whose node left the view, or
    /// that a newer pick of the node replaced, is ignored.
    pub fn files_chosen(&self, ticket: u64, answer: Result<Value, HostError>) -> Vec<Effect> {
        let Some((id, frame)) = self.requests.borrow_mut().picks.remove(&ticket) else {
            return vec![];
        };
        if !self.doc.nodes.contains_key(&id) {
            return vec![];
        }
        match answer {
            Ok(v) => self.take_files(id, &frame, v),
            Err(e) => self.files_refused(id, e),
        }
    }

    fn files_refused(&self, id: NodeId, e: HostError) -> Vec<Effect> {
        let msg = e.to_string();
        self.file_warning(
            id,
            Some(Diagnostic::new("host-denied", Severity::Warning, &msg)),
        );
        vec![Effect::Host {
            request: "files".into(),
            ok: false,
            message: Some(msg),
        }]
    }

    fn file_warning(&self, id: NodeId, d: Option<Diagnostic>) {
        let key = (id, "files".to_string());
        match (d, self.doc.nodes.get(&id)) {
            (Some(d), Some(n)) => {
                self.errors.borrow_mut().insert(key, d.on(n));
            }
            _ => {
                self.errors.borrow_mut().remove(&key);
            }
        }
    }

    /// The declared types of `id`, lowercased: a list, or a text split at commas.
    fn accepted(&self, id: NodeId, frame: &Frame) -> Vec<String> {
        let v = self.eval(id, "accept", frame);
        let items: Vec<String> = match &v {
            Value::List(l) => l.iter().map(|x| x.to_text()).collect(),
            Value::Null => vec![],
            other => other.to_text().split(',').map(str::to_string).collect(),
        };
        items
            .into_iter()
            .map(|s| s.trim().to_ascii_lowercase())
            .filter(|s| !s.is_empty())
            .collect()
    }

    fn max_bytes(&self, id: NodeId, frame: &Frame) -> u64 {
        match self.eval(id, "maxSize", frame).as_num() {
            Some(n) if n.is_finite() && n > 0.0 => (n as u64).min(MAX_FILE_BYTES),
            _ => MAX_FILE_BYTES,
        }
    }

    /// Keep what the host gave that the input takes, store it and run `onChange`.
    fn take_files(&self, id: NodeId, frame: &Frame, v: Value) -> Vec<Effect> {
        let accept = self.accepted(id, frame);
        let max = self.max_bytes(id, frame);
        let multiple = self.eval(id, "multiple", frame).truthy();
        let given: Vec<Value> = match v {
            Value::List(l) => (*l).clone(),
            Value::Null => vec![],
            one => vec![one],
        };
        let mut kept = Vec::new();
        let mut problem = None;
        for f in given {
            match file_entry(&f, &accept, max) {
                Ok(entry) => kept.push(entry),
                Err(why) => problem = problem.or(Some(why)),
            }
        }
        let room = if multiple { MAX_FILES } else { 1 };
        if kept.len() > room {
            kept.truncate(room);
            problem = problem.or(Some(if multiple {
                format!("only the first {MAX_FILES} files are kept")
            } else {
                "only one file is kept".to_string()
            }));
        }
        let d = problem.map(|m| Diagnostic::new("limit-file", Severity::Warning, m));
        self.file_warning(id, d);
        if kept.is_empty() {
            return vec![];
        }
        let value = if multiple {
            Value::list(kept)
        } else {
            kept.remove(0)
        };
        if let Err(e) = self.write_bind(id, frame, value.clone()) {
            return vec![Effect::Error(e)];
        }
        self.dispatch(id, "onChange", frame, value)
    }
}

/// One file the host gave, as the view stores it, or why it is not taken.
fn file_entry(f: &Value, accept: &[String], max: u64) -> Result<Value, String> {
    let name = file_name(&f.field("name").to_text());
    let asset = f.field("asset").to_text();
    if asset.trim().is_empty() {
        return Err(format!("{name} came without an asset"));
    }
    let size = f
        .field("size")
        .as_num()
        .filter(|n| n.is_finite() && *n >= 0.0);
    let Some(size) = size else {
        return Err(format!("{name} came without a size"));
    };
    if size as u64 > max {
        return Err(format!("{name} is larger than {}", size_text(max)));
    }
    let kind = f.field("type").to_text().trim().to_ascii_lowercase();
    if !takes(accept, &name, &kind) {
        return Err(format!("{name} is not a type this input takes"));
    }
    let mut m = BTreeMap::new();
    m.insert("name".to_string(), Value::str(&name));
    m.insert("size".to_string(), Value::Num(size.floor()));
    m.insert("type".to_string(), Value::str(&kind));
    m.insert("asset".to_string(), Value::str(asset));
    Ok(Value::map(m))
}

/// Whether a file of this name and type is one of the declared types.
pub fn takes(accept: &[String], name: &str, kind: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    accept.is_empty()
        || accept.iter().any(|a| {
            if a.starts_with('.') {
                lower.ends_with(a.as_str())
            } else if let Some(group) = a.strip_suffix("/*") {
                kind.split('/').next() == Some(group)
            } else {
                kind == a
            }
        })
}

/// A size in bytes as a reader says it: `2 MB`, `500 KB`, `12 bytes`.
pub fn size_text(bytes: u64) -> String {
    const K: u64 = 1024;
    match bytes {
        b if b >= K * K && b % (K * K) == 0 => format!("{} MB", b / (K * K)),
        b if b >= K * K => format!("{:.1} MB", b as f64 / (K * K) as f64),
        b if b >= K && b % K == 0 => format!("{} KB", b / K),
        b if b >= K => format!("{:.1} KB", b as f64 / K as f64),
        1 => "1 byte".into(),
        b => format!("{b} bytes"),
    }
}
