// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The one door to the outside world. Everything denies by default.

use std::{collections::BTreeMap, fmt, sync::Arc};

use views_expr::Value;

use crate::{Reply, Request};

/// Why the host did not answer a request. Shown to the view as `request.<name>.error`.
/// More reasons may be added, so a `match` needs a `_` arm.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum HostError {
    /// The host did not grant this.
    Denied(String),
    /// Granted, but it failed.
    Failed(String),
}

impl fmt::Display for HostError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HostError::Denied(what) => write!(f, "the host did not allow {what}"),
            HostError::Failed(why) => write!(f, "the host request failed: {why}"),
        }
    }
}

impl std::error::Error for HostError {}

/// Which components a view may use, as the host says (see [`Host::tier`]). The catalog lists
/// what each tier admits. More tiers may be added, so a `match` needs a `_` arm.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Tier {
    /// The base catalog, for a view any host draws.
    #[default]
    Base,
    /// The base catalog and the agent components, for a view written in a conversation.
    Conversation,
}

impl Tier {
    pub fn name(self) -> &'static str {
        match self {
            Tier::Base => "base",
            Tier::Conversation => "conversation",
        }
    }
}

/// Everything a view may ask of the world. A view has no network, files or data of its
/// own; the host decides what to grant. Every method denies unless the host overrides it.
pub trait Host {
    /// Read the named source for the `data` scope (`data.sales`).
    fn data(&self, name: &str) -> Result<Value, HostError> {
        Err(HostError::Denied(format!("data '{name}'")))
    }

    /// Run a named query: the `query(name, args, into)` action.
    fn query(&self, name: &str, _args: &Value) -> Result<Value, HostError> {
        Err(HostError::Denied(format!("query '{name}'")))
    }

    /// Call a named function: the `call(name, args, into?)` action.
    fn call(&self, name: &str, _args: &Value) -> Result<Value, HostError> {
        Err(HostError::Denied(format!("function '{name}'")))
    }

    /// Take a query that may be answered later. A host that answers at once needs only
    /// [`Host::query`]; one that fetches returns [`Reply::Later`] and gives the answer to
    /// `Runtime::settle` with the request's ticket.
    fn query_begin(&self, req: &Request<'_>) -> Result<Reply, HostError> {
        self.query(req.name, req.args).map(Reply::Now)
    }

    /// Take a call that may be answered later; see [`Host::query_begin`].
    fn call_begin(&self, req: &Request<'_>) -> Result<Reply, HostError> {
        self.call(req.name, req.args).map(Reply::Now)
    }

    /// Open something (a document, a link, a record): the `open(target)` action.
    fn open(&self, target: &str) -> Result<(), HostError> {
        Err(HostError::Denied(format!("opening '{target}'")))
    }

    /// Open a target with the kind the runtime read in it. The runtime calls this one; by
    /// default it hands the text to [`Host::open`]. A host that judges by kind overrides
    /// it, and should refuse [`TargetKind::Other`](crate::TargetKind::Other).
    fn open_target(&self, target: &crate::OpenTarget<'_>) -> Result<(), HostError> {
        self.open(target.text)
    }

    /// Image bytes for an asset the host knows. Views cannot name URLs.
    fn image(&self, asset: &str) -> Result<Arc<[u8]>, HostError> {
        Err(HostError::Denied(format!("image '{asset}'")))
    }

    /// May the host draw the content it knows by `name` into a `<Slot>`? The host draws it
    /// through the renderer; this only decides whether the slot is shown at all.
    fn slot(&self, name: &str) -> Result<(), HostError> {
        Err(HostError::Denied(format!("slot '{name}'")))
    }

    /// May the view show this notification? It is drawn in the window, outside the view's own
    /// box, so the host decides; the renderer draws it.
    fn notify(&self, _text: &str) -> Result<(), HostError> {
        Err(HostError::Denied("a notification".into()))
    }

    /// May the view put this question to the reader in a dialog over the window? The
    /// `confirm(text)` action; the renderer draws it and reports the answer to the runtime.
    fn confirm(&self, _text: &str) -> Result<(), HostError> {
        Err(HostError::Denied("a question to the reader".into()))
    }

    /// May the view open a dialog of its own content over the window? The `Dialog` component;
    /// the renderer draws it.
    fn dialog(&self, _title: &str) -> Result<(), HostError> {
        Err(HostError::Denied("a dialog".into()))
    }

    /// May the view put this text on the clipboard? The `copy(text)` action, from a press;
    /// the renderer writes it.
    fn copy(&self, _text: &str) -> Result<(), HostError> {
        Err(HostError::Denied("copying to the clipboard".into()))
    }

    /// Save a text file the view hands out: the `download(name, text)` action, from a press.
    /// The host asks the reader where; the name is already a plain file name.
    fn download(&self, file: &crate::Download<'_>) -> Result<(), HostError> {
        Err(HostError::Denied(format!("saving '{}'", file.name)))
    }

    /// Print the view: the `print()` action, from a press.
    fn print(&self) -> Result<(), HostError> {
        Err(HostError::Denied("printing".into()))
    }

    /// Send a message to the conversation as the reader: the `ask(text, context?)` action,
    /// from a press. A host with no conversation denies it; one may show it for approval.
    fn message(&self, _msg: &crate::Message<'_>) -> Result<(), HostError> {
        Err(HostError::Denied("a message to the conversation".into()))
    }

    /// Let the reader choose files for a `FileInput`, or take the files they dropped on it.
    /// Answer with a list of `{name, size, type, asset}`, at once or later through
    /// `Runtime::files_chosen` with the pick's ticket. Never give a path or the bytes: the
    /// asset names the file for [`Host::image`] and the host's own requests.
    fn pick_files(&self, _pick: &crate::FilePick<'_>) -> Result<Reply, HostError> {
        Err(HostError::Denied("choosing files".into()))
    }

    /// Must everything the view opens over other content (a popover, a menu, a tooltip, the
    /// list of a `Select`, a calendar, a dialog, a question, a notification) stay inside the
    /// pane's own bounds? The pane asks once, when it is made. True (the default) places and
    /// clips every such popup to the pane's box; a host that lets the view's popups reach over
    /// the whole window returns false.
    fn contain_overlays(&self) -> bool {
        true
    }

    /// The tier the view is drawn in. The base tier (the default) draws no agent component; a
    /// host that shows views a model wrote in a conversation says [`Tier::Conversation`]. No
    /// tier draws a gate.
    fn tier(&self) -> Tier {
        Tier::Base
    }

    /// The time, for `today()`, `now()` and `Timer`. The runtime asks once per frame. A host
    /// that gives none (the default) leaves those formulas null and timers still.
    fn time(&self) -> Option<crate::Time> {
        None
    }

    /// The reader's language and zone, how the view is shown, and the engine's words in the
    /// reader's language. The runtime asks once per frame; a change is seen in that frame.
    /// The default leaves everything to the app: English, and the app's own presentation.
    fn context(&self) -> crate::HostContext {
        crate::HostContext::default()
    }

    /// The seed of the generator `random()`, `randomInt()` and `shuffle()` draw from, read
    /// the first time a view draws. One seed gives one sequence, so a test or a replay draws
    /// the same numbers. A host that gives none (the default) makes those functions an error.
    fn random_seed(&self) -> Option<u64> {
        None
    }

    /// What this viewer saved of this artifact on an earlier visit, as a record: the starting
    /// `saved` scope. Asked once, when the view starts. A refusal (the default) means nothing
    /// is kept: `saved` then lives as long as the view, like `local`.
    fn saved(&self) -> Result<Value, HostError> {
        Err(HostError::Denied("saved state".into()))
    }

    /// Keep `value` as what this viewer saved of this artifact. Writes are held a moment and
    /// sent together (see [`crate::SAVE_AFTER`]); a host that refused [`Host::saved`] is
    /// never asked. A view never names another artifact's saved state.
    fn save(&self, _value: &Value) -> Result<(), HostError> {
        Err(HostError::Denied("saved state".into()))
    }

    /// The runtime stopped waiting for the request with this ticket (cancelled, timed out,
    /// its node left the view, a newer request of the same name replaced it, or it was
    /// answered `Reply::Later` while `MAX_WAITING` others were waiting): its work may stop,
    /// and its answer will be ignored.
    fn cancel(&self, _ticket: u64) {}
}

/// The default host: denies everything.
#[derive(Clone, Copy, Debug, Default)]
pub struct DenyAll;

impl Host for DenyAll {}

/// An in-memory host with fixed data, used by tests, screenshots and the playground.
/// Queries and calls named in `results` return that value; `open` records the target; slots
/// named in `slots` are granted, and so are the images in `images`. Notifications and
/// questions are allowed and recorded in `said`; dialogs are allowed, and popups reach over
/// the window unless it is made `contained`. Requests named in
/// `later` are taken for later and listed in `asked`, for the test to settle; the tickets
/// the runtime stopped waiting for are in `cancelled`.
///
/// Make one with `FixtureHost::default()` and the `with_*` setters; fields may be added.
#[derive(Debug, Default)]
#[non_exhaustive]
pub struct FixtureHost {
    pub data: BTreeMap<String, Value>,
    pub results: BTreeMap<String, Value>,
    pub opened: std::cell::RefCell<Vec<String>>,
    pub slots: std::collections::BTreeSet<String>,
    pub images: BTreeMap<String, Arc<[u8]>>,
    pub said: std::cell::RefCell<Vec<String>>,
    pub later: std::collections::BTreeSet<String>,
    pub asked: std::cell::RefCell<Vec<(u64, String)>>,
    pub cancelled: std::cell::RefCell<Vec<u64>>,
    /// The time this host gives; a test moves it with [`FixtureHost::advance`].
    pub time: std::cell::Cell<Option<crate::Time>>,
    /// Popups stay inside the pane (`contain_overlays`); off, they reach over the window.
    pub contained: bool,
    /// The tier it says ([`Host::tier`]); base unless made [`FixtureHost::in_tier`].
    pub tier: Tier,
    /// The seed it gives for random numbers: 0 unless made [`FixtureHost::with_seed`].
    pub seed: u64,
    /// What it keeps of `saved`: none (refused) unless made [`FixtureHost::keeping`]; each
    /// save replaces it, and `saves` counts them.
    pub kept: std::cell::RefCell<Option<Value>>,
    pub saves: std::cell::Cell<usize>,
    /// What the view handed out, allowed: `copy <text>`, `download <name>`, `print` and
    /// `ask <text>`.
    pub handed: std::cell::RefCell<Vec<String>>,
    /// The answer to every `FileInput` pick; none takes picks for later, listed in `asked`
    /// as `files`.
    pub files: Option<Value>,
    /// The context it gives; a test changes it with [`FixtureHost::set_context`].
    pub context: std::cell::RefCell<crate::HostContext>,
}

impl FixtureHost {
    pub fn with_data(mut self, name: &str, v: Value) -> Self {
        self.data.insert(name.into(), v);
        self
    }

    pub fn with_slot(mut self, name: &str) -> Self {
        self.slots.insert(name.into());
        self
    }

    pub fn with_image(mut self, name: &str, bytes: impl Into<Arc<[u8]>>) -> Self {
        self.images.insert(name.into(), bytes.into());
        self
    }

    /// Say this tier.
    pub fn in_tier(mut self, tier: Tier) -> Self {
        self.tier = tier;
        self
    }

    /// Keep the view's popups inside its pane.
    pub fn contained(mut self) -> Self {
        self.contained = true;
        self
    }

    /// Give this time: seconds since 1970 in UTC and the reader's offset in minutes.
    pub fn with_time(self, seconds: f64, offset_minutes: i32) -> Self {
        self.time.set(Some(crate::Time {
            seconds,
            offset_minutes,
        }));
        self
    }

    /// Give this context: locale, zone, presentation and words.
    pub fn with_context(self, ctx: crate::HostContext) -> Self {
        *self.context.borrow_mut() = ctx;
        self
    }

    /// Change the context, as a host does when the reader changes a setting.
    pub fn set_context(&self, ctx: crate::HostContext) {
        *self.context.borrow_mut() = ctx;
    }

    /// Move the time forward. Nothing here follows a real clock.
    pub fn advance(&self, seconds: f64) {
        if let Some(mut t) = self.time.get() {
            t.seconds += seconds;
            self.time.set(Some(t));
        }
    }

    /// Answer requests of this name later instead of at once.
    pub fn with_later(mut self, name: &str) -> Self {
        self.later.insert(name.into());
        self
    }

    fn begin(&self, req: &Request<'_>, now: Result<Value, HostError>) -> Result<Reply, HostError> {
        if self.later.contains(req.name) {
            self.asked
                .borrow_mut()
                .push((req.ticket, req.name.to_string()));
            return Ok(Reply::Later);
        }
        now.map(Reply::Now)
    }

    /// Give this seed for random numbers.
    pub fn with_seed(mut self, seed: u64) -> Self {
        self.seed = seed;
        self
    }

    /// Keep `saved`, starting from `start` (a record).
    pub fn keeping(self, start: Value) -> Self {
        *self.kept.borrow_mut() = Some(start);
        self
    }

    /// Answer every file pick at once with these files.
    pub fn with_files(mut self, files: Value) -> Self {
        self.files = Some(files);
        self
    }

    pub fn with_result(mut self, name: &str, v: Value) -> Self {
        self.results.insert(name.into(), v);
        self
    }
}

impl Host for FixtureHost {
    fn context(&self) -> crate::HostContext {
        self.context.borrow().clone()
    }

    /// The fixture lets popups reach over the window unless made with `contained`.
    fn contain_overlays(&self) -> bool {
        self.contained
    }

    fn data(&self, name: &str) -> Result<Value, HostError> {
        self.data
            .get(name)
            .cloned()
            .ok_or_else(|| HostError::Denied(format!("data '{name}'")))
    }

    fn query(&self, name: &str, _: &Value) -> Result<Value, HostError> {
        self.results
            .get(name)
            .cloned()
            .ok_or_else(|| HostError::Denied(format!("query '{name}'")))
    }

    fn call(&self, name: &str, _: &Value) -> Result<Value, HostError> {
        self.results
            .get(name)
            .cloned()
            .ok_or_else(|| HostError::Denied(format!("function '{name}'")))
    }

    fn query_begin(&self, req: &Request<'_>) -> Result<Reply, HostError> {
        self.begin(req, self.query(req.name, req.args))
    }

    fn call_begin(&self, req: &Request<'_>) -> Result<Reply, HostError> {
        self.begin(req, self.call(req.name, req.args))
    }

    fn open(&self, target: &str) -> Result<(), HostError> {
        self.opened.borrow_mut().push(target.to_string());
        Ok(())
    }

    fn image(&self, asset: &str) -> Result<Arc<[u8]>, HostError> {
        self.images
            .get(asset)
            .cloned()
            .ok_or_else(|| HostError::Denied(format!("image '{asset}'")))
    }

    fn slot(&self, name: &str) -> Result<(), HostError> {
        if self.slots.contains(name) {
            Ok(())
        } else {
            Err(HostError::Denied(format!("slot '{name}'")))
        }
    }

    fn notify(&self, text: &str) -> Result<(), HostError> {
        self.said.borrow_mut().push(text.to_string());
        Ok(())
    }

    fn confirm(&self, text: &str) -> Result<(), HostError> {
        self.said.borrow_mut().push(text.to_string());
        Ok(())
    }

    fn dialog(&self, _title: &str) -> Result<(), HostError> {
        Ok(())
    }

    fn copy(&self, text: &str) -> Result<(), HostError> {
        self.handed.borrow_mut().push(format!("copy {text}"));
        Ok(())
    }

    fn download(&self, file: &crate::Download<'_>) -> Result<(), HostError> {
        self.handed
            .borrow_mut()
            .push(format!("download {}", file.name));
        Ok(())
    }

    fn print(&self) -> Result<(), HostError> {
        self.handed.borrow_mut().push("print".into());
        Ok(())
    }

    fn message(&self, msg: &crate::Message<'_>) -> Result<(), HostError> {
        self.handed.borrow_mut().push(format!("ask {}", msg.text));
        Ok(())
    }

    fn pick_files(&self, pick: &crate::FilePick<'_>) -> Result<Reply, HostError> {
        match &self.files {
            Some(v) => Ok(Reply::Now(v.clone())),
            None => {
                self.asked.borrow_mut().push((pick.ticket, "files".into()));
                Ok(Reply::Later)
            }
        }
    }

    fn time(&self) -> Option<crate::Time> {
        self.time.get()
    }

    fn tier(&self) -> Tier {
        self.tier
    }

    fn random_seed(&self) -> Option<u64> {
        Some(self.seed)
    }

    fn saved(&self) -> Result<Value, HostError> {
        (self.kept.borrow().clone()).ok_or_else(|| HostError::Denied("saved state".into()))
    }

    fn save(&self, value: &Value) -> Result<(), HostError> {
        let mut kept = self.kept.borrow_mut();
        if kept.is_none() {
            return Err(HostError::Denied("saved state".into()));
        }
        *kept = Some(value.clone());
        self.saves.set(self.saves.get() + 1);
        Ok(())
    }

    fn cancel(&self, ticket: u64) {
        self.cancelled.borrow_mut().push(ticket);
    }
}
