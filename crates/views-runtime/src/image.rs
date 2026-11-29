// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Images: bytes the host resolves by name. A view never names a URL or a path.

use std::sync::Arc;

use views_ir::{Diagnostic, NodeId, Severity};

use crate::{Frame, HostError, Runtime};

/// The largest image a host may hand to a view, in bytes.
pub const MAX_IMAGE_BYTES: usize = 8 * 1024 * 1024;

/// True when a name is really a place to fetch from: a URL, a data URL or a file path.
/// Such a name is refused before the host is asked.
pub fn is_location(name: &str) -> bool {
    let n = name.trim();
    n.contains("://")
        || n.contains('\\')
        || n.starts_with('/')
        || n.starts_with("./")
        || n.starts_with("../")
        || n.starts_with("data:")
        || n.starts_with("www.")
}

/// An image the host provided: the name the view asked for and the bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HostImage {
    pub name: String,
    pub bytes: Arc<[u8]>,
}

impl Runtime {
    /// The image a node's `prop` names: the asset name and the host's bytes. The host is
    /// asked once per name and its answer is kept for the life of the runtime. A denied or
    /// failed request is a `host-denied` diagnostic on the node; a name that is a URL or a
    /// path is `url-not-allowed` and never reaches the host. `Ok(None)` when the prop is
    /// missing or empty.
    pub fn image(
        &self,
        id: NodeId,
        prop: &str,
        frame: &Frame,
    ) -> Result<Option<HostImage>, HostError> {
        let name = self.eval(id, prop, frame).to_text().trim().to_string();
        let key = (id, format!("{prop}:image"));
        if name.is_empty() {
            self.errors.borrow_mut().remove(&key);
            return Ok(None);
        }
        let answer = if is_location(&name) {
            Err(HostError::Denied("a URL or path as an image".into()))
        } else {
            self.images
                .borrow_mut()
                .entry(name.clone())
                .or_insert_with(|| match self.host.image(&name) {
                    Ok(b) if b.len() > MAX_IMAGE_BYTES => Err(HostError::Failed(format!(
                        "image '{name}' is larger than {} MB",
                        MAX_IMAGE_BYTES / (1024 * 1024)
                    ))),
                    other => other,
                })
                .clone()
        };
        match answer {
            Ok(bytes) => {
                self.errors.borrow_mut().remove(&key);
                Ok(Some(HostImage { name, bytes }))
            }
            Err(e) => {
                let code = if is_location(&name) {
                    "url-not-allowed"
                } else {
                    "host-denied"
                };
                let mut d = Diagnostic::new(code, Severity::Warning, e.to_string());
                if let Some(n) = self.doc.nodes.get(&id) {
                    d = d.on(n);
                }
                if code == "url-not-allowed" {
                    d = d.hint("use a name the host provides");
                }
                self.errors.borrow_mut().insert(key, d);
                Err(e)
            }
        }
    }

    /// Forget the host's answers, so the next frame asks again (after a grant changed).
    pub fn forget_images(&self) {
        self.images.borrow_mut().clear();
    }
}
