// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Where versions of views are kept. Every version is kept whole and never changed: a pick
//! or an answer that names a version can always be read back.

use serde::Serialize;

/// One stored version of a view. Fields may be added.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[non_exhaustive]
pub struct Stored {
    pub id: String,
    /// From 1, one more with every update.
    pub version: u64,
    pub title: String,
    pub source: String,
    /// The version had no error diagnostics.
    pub ok: bool,
}

impl Stored {
    pub fn new(
        id: impl Into<String>,
        version: u64,
        title: impl Into<String>,
        source: impl Into<String>,
        ok: bool,
    ) -> Stored {
        Stored {
            id: id.into(),
            version,
            title: title.into(),
            source: source.into(),
            ok,
        }
    }
}

/// A view in the store, without its source. Fields may be added.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[non_exhaustive]
pub struct Summary {
    pub id: String,
    pub title: String,
    /// The newest version.
    pub version: u64,
}

/// Why the store refused to keep a version. More reasons may be added.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "error", rename_all = "snake_case")]
#[non_exhaustive]
pub enum StoreError {
    /// No view has this id.
    UnknownArtifact { id: String },
    /// The version is not the one after the newest: another writer got there first.
    Conflict { id: String, newest: u64 },
    /// The store could not keep it (full, or failing). `message` is for the log.
    Unavailable { message: String },
}

impl std::fmt::Display for StoreError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StoreError::UnknownArtifact { id } => write!(f, "no view has the id {id:?}"),
            StoreError::Conflict { id, newest } => {
                write!(f, "view {id:?} is already at version {newest}")
            }
            StoreError::Unavailable { message } => write!(f, "the store is unavailable: {message}"),
        }
    }
}

impl std::error::Error for StoreError {}

/// The versions of the views one conversation wrote.
///
/// A host implements it over its own storage (each version as a body of [`crate::MEDIA_TYPE`]
/// and an entry in the conversation's log, for example). Ids are the store's to assign and
/// must be unique within the conversation.
pub trait ArtifactStore {
    /// Keep version 1 of a new view and return its id.
    fn create(&mut self, title: &str, source: &str, ok: bool) -> Result<String, StoreError>;
    /// Keep the next version of a view. `version` is one more than its newest version.
    fn push(&mut self, id: &str, version: u64, source: &str, ok: bool) -> Result<(), StoreError>;
    /// The newest version of a view.
    fn latest(&self, id: &str) -> Option<Stored>;
    /// One version of a view.
    fn get(&self, id: &str, version: u64) -> Option<Stored>;
    /// Every view, oldest first.
    fn list(&self) -> Vec<Summary>;
}

/// A store in memory. Ids are `view_1`, `view_2`, and so on, in order of creation.
#[derive(Clone, Debug, Default)]
pub struct MemoryStore {
    views: Vec<Entry>,
}

#[derive(Clone, Debug)]
struct Entry {
    id: String,
    title: String,
    /// Source and `ok` of each version; index 0 is version 1.
    versions: Vec<(String, bool)>,
}

impl MemoryStore {
    fn entry(&self, id: &str) -> Option<&Entry> {
        self.views.iter().find(|e| e.id == id)
    }

    fn stored(e: &Entry, version: u64) -> Option<Stored> {
        let ix = usize::try_from(version.checked_sub(1)?).ok()?;
        let (source, ok) = e.versions.get(ix)?;
        Some(Stored::new(&e.id, version, &e.title, source, *ok))
    }
}

impl ArtifactStore for MemoryStore {
    fn create(&mut self, title: &str, source: &str, ok: bool) -> Result<String, StoreError> {
        let id = format!("view_{}", self.views.len() + 1);
        self.views.push(Entry {
            id: id.clone(),
            title: title.to_string(),
            versions: vec![(source.to_string(), ok)],
        });
        Ok(id)
    }

    fn push(&mut self, id: &str, version: u64, source: &str, ok: bool) -> Result<(), StoreError> {
        let Some(e) = self.views.iter_mut().find(|e| e.id == id) else {
            return Err(StoreError::UnknownArtifact { id: id.to_string() });
        };
        let newest = e.versions.len() as u64;
        if version != newest + 1 {
            return Err(StoreError::Conflict {
                id: id.to_string(),
                newest,
            });
        }
        e.versions.push((source.to_string(), ok));
        Ok(())
    }

    fn latest(&self, id: &str) -> Option<Stored> {
        let e = self.entry(id)?;
        MemoryStore::stored(e, e.versions.len() as u64)
    }

    fn get(&self, id: &str, version: u64) -> Option<Stored> {
        MemoryStore::stored(self.entry(id)?, version)
    }

    fn list(&self) -> Vec<Summary> {
        self.views
            .iter()
            .map(|e| Summary {
                id: e.id.clone(),
                title: e.title.clone(),
                version: e.versions.len() as u64,
            })
            .collect()
    }
}
