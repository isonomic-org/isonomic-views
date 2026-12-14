// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The validator runs once per version of the artifact: its report is kept until the source
//! changes, so a pane drawn every frame does not check the whole view every frame.

use std::cell::{Cell, RefCell};

use views_ir::Diagnostic;

use crate::ViewPane;

/// What the report depends on: the artifact's version, the bytes it dropped past the source
/// limit, and whether its last change was an append.
type Key = (u64, usize, bool);

#[derive(Default)]
pub(crate) struct Cache {
    report: RefCell<Option<(Key, Vec<Diagnostic>)>>,
    runs: Cell<u64>,
}

impl ViewPane {
    /// The validator's report on the artifact against the host's tier, run once per version.
    pub(crate) fn checked_artifact(&self) -> Vec<Diagnostic> {
        let a = &self.artifact;
        let key = (a.version(), a.dropped(), a.is_streaming());
        let mut report = self.checked.report.borrow_mut();
        if let Some((k, d)) = report.as_ref()
            && *k == key
        {
            return d.clone();
        }
        self.checked.runs.set(self.checked.runs.get() + 1);
        let d = views_catalog::validate_artifact_in(a, self.rt.host().tier());
        *report = Some((key, d.clone()));
        d
    }

    #[doc(hidden)]
    /// Times the validator ran over the artifact: once per version of it.
    pub fn validations(&self) -> u64 {
        self.checked.runs.get()
    }
}
