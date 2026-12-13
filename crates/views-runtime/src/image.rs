// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Images: bytes the host resolves by name. A view never names a URL or a path.

use std::sync::Arc;

use views_ir::{Diagnostic, NodeId, Severity};

use crate::{Frame, HostError, Inst, Runtime};

/// The largest image a host may hand to a view by default, in bytes (`Limits::max_image_bytes`).
pub const MAX_IMAGE_BYTES: usize = 8 * 1024 * 1024;

/// `n` bytes in the largest whole unit.
fn bytes(n: usize) -> String {
    match n {
        n if n >= 1 << 20 && n % (1 << 20) == 0 => format!("{} MB", n >> 20),
        n if n >= 1 << 10 && n % (1 << 10) == 0 => format!("{} KB", n >> 10),
        n => format!("{n} bytes"),
    }
}

/// True when a name is really a place to fetch from: a URL (in any case), a `data:`,
/// `file:`, `blob:` or `mailto:` address, a file path or a drive letter (`C:/x`). Such a name
/// is refused before the host is asked.
pub fn is_location(name: &str) -> bool {
    let n = name.trim().to_ascii_lowercase();
    let b = n.as_bytes();
    let drive = b.len() >= 2
        && b[0].is_ascii_alphabetic()
        && b[1] == b':'
        && b.get(2).is_none_or(|c| *c == b'/' || *c == b'\\');
    const SCHEMES: [&str; 10] = [
        "data:",
        "file:",
        "blob:",
        "mailto:",
        "http:",
        "https:",
        "ftp:",
        "javascript:",
        "about:",
        "filesystem:",
    ];
    drive
        || n.contains("://")
        || n.contains('\\')
        || n.starts_with('/')
        || n.starts_with("./")
        || n.starts_with("../")
        || n.starts_with("~/")
        || n.starts_with("www.")
        || SCHEMES.iter().any(|s| n.starts_with(s))
}

/// The key of the picture warning of one instance of a text body: a body outside a `For`
/// has one; inside, each instance has its own.
fn text_key(inst: &Inst) -> String {
    let at: Vec<String> = inst.0.iter().map(u64::to_string).collect();
    match at.is_empty() {
        true => TEXT_IMAGE.to_string(),
        false => format!("{TEXT_IMAGE}@{}", at.join(".")),
    }
}

/// The instance a key made by [`text_key`] is for; None for any other key.
fn text_inst(key: &str) -> Option<Inst> {
    let rest = key.strip_prefix(TEXT_IMAGE)?;
    if rest.is_empty() {
        return Some(Inst::default());
    }
    let at = rest.strip_prefix('@')?;
    at.split('.')
        .map(|n| n.parse().ok())
        .collect::<Option<Vec<u64>>>()
        .map(Inst)
}

const TEXT_IMAGE: &str = "text:image";

/// An image the host provided: the name the view asked for and the bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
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
        match self.ask_image(&name) {
            Ok(bytes) => {
                self.errors.borrow_mut().remove(&key);
                Ok(Some(HostImage { name, bytes }))
            }
            Err(e) => {
                let d = self.image_refused(id, &name, &e);
                self.errors.borrow_mut().insert(key, d);
                Err(e)
            }
        }
    }

    /// The images a node's text names (the pictures in a `Markdown` body), in order: each
    /// is asked of the host exactly as [`Runtime::image`] asks for an `Image`, and is None
    /// when it was refused. The first refusal is the node's diagnostic, with the same code an
    /// `Image` would get (`url-not-allowed` for a URL or a path, which never reaches the
    /// host; `host-denied` otherwise); it goes when every image is granted. Each instance
    /// `inst` of the node (one per item of an enclosing `For`) has its own warning.
    pub fn text_images(&self, id: NodeId, inst: &Inst, names: &[String]) -> Vec<Option<HostImage>> {
        let key = (id, text_key(inst));
        let mut refused: Option<(Diagnostic, usize)> = None;
        let out = names
            .iter()
            .map(|name| {
                let name = name.trim();
                if name.is_empty() {
                    return None;
                }
                match self.ask_image(name) {
                    Ok(bytes) => Some(HostImage {
                        name: name.to_string(),
                        bytes,
                    }),
                    Err(e) => {
                        match &mut refused {
                            Some((_, n)) => *n += 1,
                            None => refused = Some((self.image_refused(id, name, &e), 1)),
                        }
                        None
                    }
                }
            })
            .collect();
        match refused {
            Some((mut d, n)) => {
                if n > 1 {
                    d.message = format!("{} (and {} more images)", d.message, n - 1);
                }
                self.errors.borrow_mut().insert(key, d);
            }
            None => {
                self.errors.borrow_mut().remove(&key);
            }
        }
        out
    }

    /// Forget the picture warnings of the text bodies `keep` says are gone: a node no longer
    /// in the view, or a loop instance no longer drawn. Also forget the warnings of
    /// [`Runtime::checked_text`] not checked since the last call, whose node was not drawn.
    /// The renderer calls it once a frame, after drawing.
    pub fn keep_text_images(&self, keep: impl Fn(NodeId, &Inst) -> bool) {
        let checked = std::mem::take(&mut *self.checked_now.borrow_mut());
        self.errors.borrow_mut().retain(|(id, key), _| {
            if let Some(inst) = crate::checked::checked_inst(key) {
                return checked.contains(&(*id, key.clone())) && keep(*id, &inst);
            }
            text_inst(key).is_none_or(|inst| keep(*id, &inst))
        });
    }

    /// The same after a frame cut by its budget, which may have skipped a node: a warning of
    /// [`Runtime::checked_text`] not checked since the last call stays while `keep` says its
    /// node and instance are still in the view, and goes when they are gone.
    pub fn keep_text_images_after_cut(&self, keep: impl Fn(NodeId, &Inst) -> bool) {
        self.checked_now.borrow_mut().clear();
        self.errors.borrow_mut().retain(|(id, key), _| {
            match crate::checked::checked_inst(key).or_else(|| text_inst(key)) {
                Some(inst) => keep(*id, &inst),
                None => true,
            }
        });
    }

    /// The host's bytes for one image name, asked once per name. A URL or a path is refused
    /// without asking, and so are bytes over `Limits::max_image_bytes`. A picture whose header
    /// declares more than [`crate::MAX_IMAGE_PIXELS`], or a GIF or WebP cut short, is refused
    /// before any decoder sees it (`limit-image`). An SVG keeps only what its own bytes hold.
    fn ask_image(&self, name: &str) -> Result<Arc<[u8]>, HostError> {
        if is_location(name) {
            return Err(HostError::Denied("a URL or path as an image".into()));
        }
        if let Some(known) = self.images.borrow().get(name) {
            return known.clone();
        }
        let answer = match self.host.image(name) {
            Ok(b) if b.len() > self.limits.max_image_bytes => Err(HostError::Failed(format!(
                "image '{name}' is larger than {}",
                bytes(self.limits.max_image_bytes)
            ))),
            Ok(b) => crate::picture::vet(b).map_err(|r| {
                self.limited.borrow_mut().insert(name.to_string());
                HostError::Failed(r.message(name))
            }),
            Err(e) => Err(e),
        };
        self.images
            .borrow_mut()
            .insert(name.to_string(), answer.clone());
        answer
    }

    /// The warning for a refused image on node `id`.
    fn image_refused(&self, id: NodeId, name: &str, e: &HostError) -> Diagnostic {
        let code = if is_location(name) {
            "url-not-allowed"
        } else if self.limited.borrow().contains(name) {
            "limit-image"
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
        d
    }

    /// Forget the host's answers, so the next frame asks again (after a grant changed).
    pub fn forget_images(&self) {
        self.images.borrow_mut().clear();
        self.limited.borrow_mut().clear();
    }

    /// Forget only the images the host denied or failed to give, so the next frame asks
    /// for those again; granted images are kept. True when there was any to forget.
    pub fn forget_refused_images(&self) -> bool {
        let mut images = self.images.borrow_mut();
        let before = images.len();
        let limited = self.limited.borrow();
        images.retain(|name, a| a.is_ok() || limited.contains(name));
        before != images.len()
    }
}
