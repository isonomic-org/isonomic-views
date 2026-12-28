// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The two ways a view is written: created by streaming, updated by small text edits.

use serde::{Deserialize, Serialize};

use crate::grow::Grow;
use crate::{Doc, Limits, Patch};

/// One find-and-replace edit. Make one with [`Edit::new`]; fields may be added.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Edit {
    pub find: String,
    pub replace: String,
}

/// Why a list of edits was refused. More reasons may be added, so a `match` needs a `_` arm.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "error", rename_all = "snake_case")]
#[non_exhaustive]
pub enum EditError {
    /// Edit `index` found nothing.
    NotFound { index: usize },
    /// Edit `index` matched `count` places; it must match exactly one.
    Ambiguous { index: usize, count: usize },
    /// Edit `index` has an empty `find`.
    Empty { index: usize },
    /// The result would exceed the source limit.
    TooLarge { bytes: usize },
}

impl Edit {
    /// Replace the one place `find` occurs with `replace`.
    pub fn new(find: impl Into<String>, replace: impl Into<String>) -> Edit {
        Edit {
            find: find.into(),
            replace: replace.into(),
        }
    }
}

impl std::fmt::Display for EditError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EditError::NotFound { index } => write!(f, "edit {index} found nothing to replace"),
            EditError::Ambiguous { index, count } => write!(
                f,
                "edit {index} matched {count} places; make its text unique"
            ),
            EditError::Empty { index } => write!(f, "edit {index} has nothing to find"),
            EditError::TooLarge { bytes } => {
                write!(f, "the source would be {bytes} bytes, over the limit")
            }
        }
    }
}

impl std::error::Error for EditError {}

/// Full re-parses since an [`Artifact`] was created, by cause. The three add up to
/// [`Artifact::full_reparses`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct ReparseCounts {
    /// A step that only added text met a parser state the streaming path does not expect.
    pub fallbacks: u64,
    /// [`Artifact::apply_edits`] succeeded.
    pub edits: u64,
    /// [`Artifact::replace_source`] with a text that does not only grow.
    pub resends: u64,
}

/// Why the map is brought up to date.
#[derive(Clone, Copy)]
enum Cause {
    Grown,
    Edit,
    Resend,
}

/// A view's source and node map, kept in step.
///
/// While the source only grows, each change re-parses only from the construct the previous
/// end of the source cut off; settled subtrees are not looked at again. Any other change
/// re-parses in full, aligning against the previous map. Both give the same map and patches.
#[derive(Clone, Debug, Default)]
pub struct Artifact {
    source: String,
    doc: Doc,
    version: u64,
    limits: Limits,
    /// Streaming state for `source`, when one could be built.
    grow: Option<Grow>,
    reparses: ReparseCounts,
    /// Bytes streamed in past the source limit and not kept.
    dropped: usize,
    /// The last change was an append.
    streaming: bool,
}

impl Artifact {
    /// Start a view, empty or with initial text.
    pub fn create(initial: &str, limits: Limits) -> Artifact {
        let mut doc = Doc {
            next_id: 1,
            ..Doc::default()
        };
        let mut grow = Grow::new(&limits);
        let grow = match grow.advance(initial, &mut doc, &limits) {
            Some(_) => Some(grow),
            None => {
                doc = Doc::parse(initial, &limits);
                Grow::resync(initial, &doc, &limits)
            }
        };
        Artifact {
            source: initial.to_string(),
            doc,
            version: 1,
            limits,
            grow,
            reparses: ReparseCounts::default(),
            dropped: 0,
            streaming: false,
        }
    }

    pub fn source(&self) -> &str {
        &self.source
    }

    pub fn doc(&self) -> &Doc {
        &self.doc
    }

    /// Increases with every change.
    pub fn version(&self) -> u64 {
        self.version
    }

    /// Changes that re-parsed the whole source: anything but text added at the end, or, while
    /// streaming, a parser state the incremental path does not expect.
    pub fn full_reparses(&self) -> u64 {
        let r = self.reparses;
        r.fallbacks + r.edits + r.resends
    }

    /// The full re-parses by cause. Reading them costs nothing.
    pub fn reparse_counts(&self) -> ReparseCounts {
        self.reparses
    }

    /// Steps that only added text but fell back to a full re-parse, because the parser state
    /// was not what the streaming path expected. Edits and re-sends are not counted here.
    pub fn fallbacks(&self) -> u64 {
        self.reparses.fallbacks
    }

    /// Whether the last change was [`Artifact::append`]: the source may still be arriving.
    /// False after [`Artifact::create`], [`Artifact::replace_source`], a successful
    /// [`Artifact::apply_edits`] and [`Artifact::finish`].
    pub fn is_streaming(&self) -> bool {
        self.streaming
    }

    /// The stream has ended: the source is whole as it stands. Changes neither the source,
    /// the map nor the version; diagnostics stop waiting for nodes still arriving. A later
    /// [`Artifact::append`] streams again.
    pub fn finish(&mut self) {
        self.streaming = false;
    }

    /// Bytes streamed in past the source limit and dropped. Zero until the limit is reached.
    pub fn dropped(&self) -> usize {
        self.dropped
    }

    /// Streaming: append a chunk and return the patches.
    ///
    /// The source keeps at most the source limit: the part of a chunk past it is dropped, cut
    /// on a character boundary, and the map says `limit-source` as a build of the whole
    /// stream would. Later chunks change nothing and return no patches. Patches carry node
    /// changes only, never diagnostics: a host that follows patches reads
    /// `doc().diagnostics` after each append, and the append that cuts the source already
    /// has `limit-source` there.
    pub fn append(&mut self, chunk: &str) -> Vec<Patch> {
        self.streaming = true;
        if self.dropped > 0 {
            self.dropped += chunk.len();
            self.stretch_cut_diagnostic();
            return Vec::new();
        }
        let room = self.limits.max_source.saturating_sub(self.source.len());
        if chunk.len() <= room {
            self.source.push_str(chunk);
            return self.refresh(Cause::Grown);
        }
        let mut keep = room;
        while !chunk.is_char_boundary(keep) {
            keep -= 1;
        }
        self.source.push_str(&chunk[..keep]);
        let patches = self.refresh(Cause::Grown);
        self.dropped = chunk.len() - keep;
        if self
            .doc
            .diagnostics
            .iter()
            .any(|d| d.code == "limit-source")
        {
            self.stretch_cut_diagnostic();
        } else {
            let full = self.source.clone() + &chunk[keep..];
            let (_, diag) = crate::build::source_cut(&full, &self.limits);
            self.doc.diagnostics.splice(0..0, diag);
        }
        patches
    }

    /// Keep the end of the `limit-source` span at the end of the stream.
    fn stretch_cut_diagnostic(&mut self) {
        let end = self.source.len() + self.dropped;
        if let Some(d) = self
            .doc
            .diagnostics
            .iter_mut()
            .find(|d| d.code == "limit-source")
            && let Some(span) = &mut d.span
        {
            span.end = end;
        }
    }

    /// Replace the whole source (the host re-sent it) and return the patches.
    pub fn replace_source(&mut self, source: String) -> Vec<Patch> {
        self.replace(source, Cause::Resend)
    }

    /// Replace the whole source; `cause` is what a change that does not only grow counts as.
    fn replace(&mut self, source: String, cause: Cause) -> Vec<Patch> {
        self.streaming = false;
        let mut grown = source.starts_with(self.source.as_str());
        if self.dropped > 0 {
            // The map carries a diagnostic the streaming state does not know of: build anew.
            self.dropped = 0;
            grown = false;
        }
        self.source = source;
        self.refresh(if grown { Cause::Grown } else { cause })
    }

    /// Bring the map up to date with the source. [`Cause::Grown`]: the source only gained
    /// text at the end since the last refresh, so the streaming path is tried first.
    fn refresh(&mut self, cause: Cause) -> Vec<Patch> {
        self.version += 1;
        if let Cause::Grown = cause
            && let Some(g) = &mut self.grow
            && let Some(patches) = g.advance(&self.source, &mut self.doc, &self.limits)
        {
            return patches;
        }
        let count = match cause {
            Cause::Grown => &mut self.reparses.fallbacks,
            Cause::Edit => &mut self.reparses.edits,
            Cause::Resend => &mut self.reparses.resends,
        };
        *count += 1;
        let (doc, patches) = self.doc.reparse(&self.source, &self.limits);
        self.doc = doc;
        self.grow = Grow::resync(&self.source, &self.doc, &self.limits);
        patches
    }

    /// Update: apply edits in order, each matching exactly once in the text as it stands
    /// after the previous edits. All or nothing: on error the artifact is unchanged.
    /// While a stream runs the edits apply to the text received so far (a `find` in text
    /// still to come is [`EditError::NotFound`]), and later chunks append to the edited text.
    /// After a stream was cut at the source limit, the edits apply to the text that was kept
    /// and the cut stays: `dropped` and `limit-source` remain and later chunks are still
    /// dropped. Only [`Artifact::replace_source`] ends a cut.
    pub fn apply_edits(&mut self, edits: &[Edit]) -> Result<Vec<Patch>, EditError> {
        let mut text = self.source.clone();
        for (index, e) in edits.iter().enumerate() {
            if e.find.is_empty() {
                return Err(EditError::Empty { index });
            }
            match occurrences(&text, &e.find) {
                0 => return Err(EditError::NotFound { index }),
                1 => text = text.replacen(e.find.as_str(), &e.replace, 1),
                count => return Err(EditError::Ambiguous { index, count }),
            }
        }
        if text.len() > self.limits.max_source {
            return Err(EditError::TooLarge { bytes: text.len() });
        }
        self.streaming = false;
        if self.dropped == 0 {
            return Ok(self.replace(text, Cause::Edit));
        }
        // Edits change the text that was kept; the end that was cut off is still missing, so
        // the cut stays, now after the edited text.
        let cut = self
            .doc
            .diagnostics
            .iter()
            .find(|d| d.code == "limit-source")
            .cloned();
        self.source = text;
        let patches = self.refresh(Cause::Edit);
        if let Some(mut d) = cut {
            d.span = Some(crate::Span {
                start: self.source.len(),
                end: self.source.len() + self.dropped,
            });
            self.doc.diagnostics.insert(0, d);
        }
        Ok(patches)
    }
}

/// `edits` applied to `source` in order, as far as they apply: each must match exactly once in
/// the text as it stands (overlapping matches count, as in [`Artifact::apply_edits`]); the
/// first edit with an empty `find`, no match or several matches stops it. Answers the text and
/// how many edits applied. A live preview of an update whose edits are still arriving uses it.
pub fn apply_edits_prefix(source: &str, edits: &[Edit]) -> (String, usize) {
    let mut text = source.to_string();
    for (applied, e) in edits.iter().enumerate() {
        if occurrences(&text, &e.find) != 1 {
            return (text, applied);
        }
        text = text.replacen(e.find.as_str(), &e.replace, 1);
    }
    (text, edits.len())
}

/// Places `find` occurs in `text`, overlapping ones included: "aa" occurs twice in "aaa".
/// Linear in both lengths. Bytes suffice: a match of valid UTF-8 in valid UTF-8 always starts
/// on a character boundary.
fn occurrences(text: &str, find: &str) -> usize {
    let (t, f) = (text.as_bytes(), find.as_bytes());
    if f.is_empty() {
        return 0;
    }
    // fail[i]: length of the longest proper border of f[..=i].
    let mut fail = vec![0usize; f.len()];
    let mut k = 0;
    for i in 1..f.len() {
        while k > 0 && f[i] != f[k] {
            k = fail[k - 1];
        }
        if f[i] == f[k] {
            k += 1;
        }
        fail[i] = k;
    }
    let (mut count, mut k) = (0, 0);
    for &c in t {
        while k > 0 && c != f[k] {
            k = fail[k - 1];
        }
        if c == f[k] {
            k += 1;
        }
        if k == f.len() {
            count += 1;
            k = fail[k - 1];
        }
    }
    count
}
