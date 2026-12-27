// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The view pane: owns the source, the runtime and per-node component state.

use std::{
    collections::{HashMap, HashSet},
    rc::Rc,
};

use ui::{
    AnyElement, Context, Entity, FocusHandle, InteractiveElement, IntoElement, ParentElement,
    Render, StatefulInteractiveElement, Styled, Subscription, Window,
    component::{
        date_picker::DatePickerState, input::InputState, input::TextareaState, slider::SliderState,
        time_picker::TimePickerState,
    },
    div,
};
use views_ir::{Artifact, Diagnostic, Edit, EditError, Limits, NodeId, Patch};
use views_runtime::{DenyAll, Frame, Host, Inst, MemoryStore, Runtime, SharedHandle};

use crate::{
    budget::{Cut, FrameClock, RealClock, Rows},
    widgets::SelectEntity,
};

mod checked;
mod held;

/// Identifies the component state of one rendered instance of a node.
pub type StateKey = (NodeId, Inst);

pub(crate) enum Slot {
    Input(Entity<InputState>),
    Area(Entity<TextareaState>),
    Number(Entity<InputState>),
    Slider(Entity<SliderState>),
    Select(Entity<SelectEntity>, Vec<views_expr::Value>),
    /// A date picker, how it takes its value, and its earliest and latest day.
    Date(
        Entity<DatePickerState>,
        crate::dates::Mode,
        crate::dates::Bounds,
    ),
    Time(Entity<TimePickerState>, crate::widgets::Clock),
    Combo(Entity<crate::widgets::ComboEntity>, crate::widgets::Made),
    /// A one-time code, the number of its digits, and the digits last bound to it.
    Code(Entity<ui::component::input::OtpState>, usize, String),
    Tree(Entity<ui::component::tree::TreeState>, crate::tree::Made),
}

pub(crate) struct Held {
    pub slot: Slot,
    pub _subs: Vec<Subscription>,
}

/// A live view. Feed it source (all at once, streamed, or as edits); it renders native
/// components and keeps their state across updates, keyed by node ID.
pub struct ViewPane {
    pub(crate) artifact: Artifact,
    /// The validator's report on the artifact, kept until the artifact changes, and the
    /// times it ran.
    checked: checked::Cache,
    /// Times the validator ran. For tests and the report.
    pub(crate) rt: Runtime,
    pub(crate) held: HashMap<StateKey, Held>,
    pub(crate) seen: HashSet<StateKey>,
    /// UI-only state: the tab the reader pressed and the tab bar's scroll, and, once the
    /// reader has pressed one, the open accordion sections (by node), per instance.
    pub(crate) tabs: HashMap<StateKey, crate::containers::TabsState>,
    /// The tabs not shown in this frame: what is inside them lets go of its state.
    pub(crate) hidden_tabs: Vec<StateKey>,
    pub(crate) open: HashMap<StateKey, Vec<NodeId>>,
    /// The focus of each accordion section's header.
    pub(crate) heads: HashMap<StateKey, FocusHandle>,
    pub(crate) items: crate::items::Items,
    /// The focus of each button, so it can move on when its button goes.
    pub(crate) stops: crate::keep_focus::Stops,
    /// The link inside a paragraph that the pointer is over, and the one it is pressing.
    pub(crate) link_hover: Option<crate::inline::LinkAt>,
    pub(crate) link_down: Option<crate::inline::LinkAt>,
    /// The loop instance of the paragraph whose link the last release followed, and where it
    /// was released, so the table row of that instance takes no click from that release.
    /// Cleared by the next press anywhere in the pane.
    pub(crate) followed_at: Option<(views_runtime::Inst, ui::Point<ui::Pixels>)>,
    /// Whether the subtree being drawn opted out of text selection.
    pub(crate) no_select: bool,
    /// Whether the subtree being drawn is inside `truncate`: its text keeps to one line.
    pub(crate) one_line: bool,
    /// Whether the element being drawn lays out in a row: see [`crate::style::hold`].
    pub(crate) in_row: bool,
    /// Focus for the view as a whole: a drag over its text takes it, so copy reaches the view.
    pub(crate) focus: Option<FocusHandle>,
    /// Clamped texts the reader opened, and those the last paint found cut to fit.
    pub(crate) expanded: HashSet<StateKey>,
    pub(crate) cut: HashSet<StateKey>,
    /// Set while an expandable text is built: its text element reports whether it is cut.
    pub(crate) watch_cut: Option<crate::select::OnCut>,
    /// The text the last paint drew, for copy and select all, and the focus of each link.
    pub(crate) sel: crate::copy::SelState,
    /// Images by asset name: the host's bytes and the picture made from them, if they are one.
    pub(crate) pictures: HashMap<String, crate::image::Picture>,
    pub(crate) contain: crate::contain::Contain,
    /// Each Markdown body last read, per instance, and the pictures it names.
    pub(crate) markdown: HashMap<StateKey, (String, std::sync::Arc<[crate::markdown::Picture]>)>,
    /// Text each node showed in the last frame (first instance). For tests and the report.
    pub(crate) shown: HashMap<NodeId, String>,
    pub(crate) clock: Box<dyn FrameClock>,
    /// Elements built since the clock started, against `Limits::max_render_elements`.
    pub(crate) built: usize,
    /// Elements the pane's own view built in the last frame.
    pub(crate) frame_elements: usize,
    pub(crate) truncated: bool,
    /// Where the last frame was cut, if it was.
    pub(crate) cut_at: Option<Cut>,
    /// The lists this frame reached and the rows they hold, drawn or not.
    pub(crate) rows: Rows,
    /// Notifications and questions the last actions asked for, not yet shown.
    pub(crate) outbox: Vec<views_runtime::Effect>,
    /// Keeps notifications inside the window as it is resized.
    pub(crate) fit: Option<Subscription>,
    /// The buttons the reader clicked since the last frame.
    pub(crate) pressed: HashSet<StateKey>,
    /// Whether a question's dialog is open, and how many of each were shown.
    pub(crate) asked: bool,
    pub(crate) overlays: (u64, u64),
    pub(crate) newest: crate::notes::Newest,
    /// The dialogs the pane has open, oldest first; the `Dialog` nodes this frame found with
    /// a true value; and whether the content of a dialog is being built.
    pub(crate) dialogs: Vec<crate::dialog::OpenDialog>,
    pub(crate) dialogs_wanted: Vec<(NodeId, Frame)>,
    pub(crate) in_dialog: bool,
    /// Popovers the reader opened that are not bound to state; the state the content of each
    /// open popover used; and the open popovers met since the last frame began.
    pub(crate) popped: HashSet<StateKey>,
    pub(crate) popovers: HashMap<StateKey, HashSet<StateKey>>,
    pub(crate) popovers_met: HashSet<StateKey>,
    /// The open popovers whose button went out of sight and that were told to close (see
    /// `sight.rs`).
    pub(crate) unseen: crate::sight::Unseen,
    /// The month pickers whose grid is open, each with the year it shows.
    pub(crate) months: HashMap<StateKey, i64>,
    /// The sort and page a reader picked in each table, and what it showed last.
    pub(crate) tables: HashMap<StateKey, crate::table::TableState>,
    /// The series a reader hid in each chart's legend, and where the pointer is over it.
    pub(crate) charts: HashMap<StateKey, crate::chart_hover::ChartState>,
    pub(crate) slot_content: Option<Box<dyn crate::SlotContent>>,
    pub(crate) slots_shown: Vec<views_runtime::SlotRequest>,
    /// What each field showed around its control in the last frame.
    pub(crate) field_notes: crate::field::FieldNotes,
    /// The fields whose control the last frame drew with the invalid look.
    pub(crate) rings: HashSet<NodeId>,
    /// Text fields drawn as passwords, so a change of `type` masks or unmasks them once.
    pub(crate) masked: HashSet<StateKey>,
    /// The placeholder and rows each text field's state was last given, so an edit or a
    /// streamed prop reaches a field that already holds the reader's text.
    pub(crate) given: HashMap<StateKey, (String, usize)>,
    /// The pane's width this frame, which the responsive class prefixes read, and the widths
    /// the last paint measured.
    pub(crate) width: f32,
    pub(crate) widths: crate::layout::Widths,
    /// The forms being drawn, innermost last, and the form of each field and button.
    pub(crate) forms: Vec<crate::form::Met>,
    pub(crate) form_of: crate::form::FormOf,
    /// What each form drawn in this frame says under its fields.
    pub(crate) form_notes: HashMap<NodeId, &'static str>,
    pub(crate) visits: crate::form::Visits,
    /// Asks for a frame when the next timer of the view is due.
    pub(crate) wake: Option<ui::Task<()>>,
    /// Set on the first frame: the listener the store took, if it tells of changes.
    pub(crate) watching: Option<Option<views_runtime::ListenerId>>,
    frames: u64,
    pub(crate) build_us: u64,
}

impl ViewPane {
    /// A pane with the default host (denies everything) and its own shared store.
    pub fn new(source: &str) -> ViewPane {
        ViewPane::with_host(
            source,
            Rc::new(DenyAll),
            MemoryStore::handle(),
            Limits::default(),
        )
    }

    /// A pane over `source` whose outside world is `host` (it denies whatever it does not
    /// override), whose `shared` state lives in `store` (give viewers of the same view the
    /// same store) and which keeps to `limits`. The source may be empty or partial: a pane
    /// that is streamed into starts from `""`.
    pub fn with_host(
        source: &str,
        host: Rc<dyn Host>,
        store: SharedHandle,
        limits: Limits,
    ) -> ViewPane {
        let artifact = Artifact::create(source, limits);
        let required = host.contain_overlays();
        let rt = Runtime::new(artifact.doc().clone(), host, store, limits);
        ViewPane {
            artifact,
            checked: Default::default(),
            rt,
            held: HashMap::new(),
            seen: HashSet::new(),
            tabs: HashMap::new(),
            hidden_tabs: vec![],
            open: HashMap::new(),
            heads: HashMap::new(),
            items: Default::default(),
            stops: Default::default(),
            link_hover: None,
            link_down: None,
            followed_at: None,
            no_select: false,
            one_line: false,
            in_row: false,
            focus: None,
            expanded: HashSet::new(),
            cut: HashSet::new(),
            watch_cut: None,
            sel: Default::default(),
            pictures: HashMap::new(),
            contain: crate::contain::Contain::new(required),
            markdown: HashMap::new(),
            shown: HashMap::new(),
            clock: Box::new(RealClock(None)),
            built: 0,
            frame_elements: 0,
            truncated: false,
            cut_at: None,
            rows: Rows::default(),
            outbox: Vec::new(),
            fit: None,
            pressed: HashSet::new(),
            asked: false,
            overlays: (0, 0),
            newest: Default::default(),
            dialogs: Vec::new(),
            dialogs_wanted: Vec::new(),
            in_dialog: false,
            popped: HashSet::new(),
            popovers: HashMap::new(),
            popovers_met: HashSet::new(),
            unseen: Default::default(),
            months: HashMap::new(),
            tables: HashMap::new(),
            charts: HashMap::new(),
            slot_content: None,
            slots_shown: Vec::new(),
            wake: None,
            watching: None,
            field_notes: Default::default(),
            rings: HashSet::new(),
            masked: HashSet::new(),
            given: HashMap::new(),
            width: 0.0,
            widths: Default::default(),
            forms: Vec::new(),
            form_of: Default::default(),
            form_notes: Default::default(),
            visits: Default::default(),
            frames: 0,
            build_us: 0,
        }
    }

    #[doc(hidden)]
    /// Replace the render clock (tests).
    pub fn set_clock(&mut self, clock: Box<dyn FrameClock>) {
        self.clock = clock;
    }

    /// Ask the host again for the pictures it denied or failed to give (after a grant
    /// changed); granted ones are kept and not asked for again.
    pub fn retry_images(&mut self, cx: &mut Context<Self>) {
        if self.rt.forget_refused_images() {
            cx.notify();
        }
    }

    /// The source as it stands now.
    pub fn source(&self) -> &str {
        self.artifact.source()
    }

    /// The view's live state, for reading what [`ViewPane::state`] does not cover.
    pub fn runtime(&self) -> &Runtime {
        &self.rt
    }

    /// Streaming: append a chunk of source. Every prefix renders; IDs of nodes already shown
    /// do not change as more arrives.
    pub fn append(&mut self, chunk: &str, cx: &mut Context<Self>) -> Vec<Patch> {
        let p = self.artifact.append(chunk);
        self.refresh(&p, cx);
        p
    }

    /// Replace the whole source. Nodes that are still there keep their IDs and state.
    pub fn set_source(&mut self, source: &str, cx: &mut Context<Self>) -> Vec<Patch> {
        let p = self.artifact.replace_source(source.to_string());
        self.refresh(&p, cx);
        p
    }

    /// Update: apply find/replace edits, all or nothing. On an error the source is unchanged
    /// and the error says which edit failed and why.
    pub fn apply_edits(
        &mut self,
        edits: &[Edit],
        cx: &mut Context<Self>,
    ) -> Result<Vec<Patch>, EditError> {
        let p = self.artifact.apply_edits(edits)?;
        self.refresh(&p, cx);
        Ok(p)
    }

    /// Hand the runtime the change: only the nodes the patches name are copied into it.
    fn refresh(&mut self, patches: &[Patch], cx: &mut Context<Self>) {
        self.rt.apply(self.artifact.doc(), patches);
        cx.notify();
    }

    /// Everything wrong with the view: parse and limit problems, catalog checks, and runtime
    /// errors. While the view streams in, catalog checks of the nodes still arriving wait.
    pub fn diagnostics(&self) -> Vec<Diagnostic> {
        let mut d = self.checked_artifact();
        // A problem both find (a formula that does not parse) is listed once, with the
        // validator's hint. The two may name an expression child's prop differently, so the
        // message is compared after its "prop: " part.
        let what = |m: &str| m.split_once(": ").map_or(m, |(_, w)| w).to_string();
        for r in self.rt.diagnostics() {
            let same = |v: &Diagnostic| {
                (&v.code, v.node, what(&v.message)) == (&r.code, r.node, what(&r.message))
            };
            if !d.iter().any(same) {
                d.push(r);
            }
        }
        d.extend(self.cut_diagnostic());
        d
    }

    /// The text a node showed in the last frame.
    pub fn shown(&self, id: NodeId) -> Option<&str> {
        self.shown.get(&id).map(String::as_str)
    }

    /// The first node with this tag, in document order.
    pub fn find(&self, tag: &str) -> Option<NodeId> {
        let doc = self.artifact.doc();
        doc.preorder()
            .into_iter()
            .find(|id| doc.nodes[id].tag == tag)
    }

    #[doc(hidden)]
    /// The link inside a paragraph that the pointer is over, if any.
    pub fn hovered_link(&self) -> Option<NodeId> {
        self.link_hover.as_ref().map(|l| l.1)
    }

    #[doc(hidden)]
    /// How the link node `link` inside a paragraph is drawn now.
    pub fn link_look(&self, link: NodeId) -> crate::LinkLook {
        let on = |at: &Option<crate::inline::LinkAt>| at.as_ref().is_some_and(|a| a.1 == link);
        crate::LinkLook::of(on(&self.link_hover), on(&self.link_down))
    }

    #[doc(hidden)]
    /// How many clamped texts were cut to fit in the last paint, and how many the reader has
    /// opened.
    pub fn clamp_counts(&self) -> (usize, usize) {
        (self.cut.len(), self.expanded.len())
    }

    #[doc(hidden)]
    /// Number of live component-state entities.
    pub fn state_count(&self) -> usize {
        self.held.len()
    }

    /// The last frame ran out of its budget and skipped part of the view.
    pub fn truncated(&self) -> bool {
        self.truncated
    }

    #[doc(hidden)]
    pub fn frames(&self) -> u64 {
        self.frames
    }

    /// Time the last frame spent building elements, in microseconds (layout and paint follow).
    pub fn build_us(&self) -> u64 {
        self.build_us
    }
}

impl Render for ViewPane {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.frames += 1;
        let loaded = self.rt.load();
        self.took(loaded, cx);
        let ticked = self.rt.tick();
        self.took(ticked, cx);
        self.show_overlays(window, cx);
        self.enter_dialog(window, cx);
        self.watch_shared(cx);
        self.rt.sync();
        self.seen.clear();
        self.hidden_tabs.clear();
        self.rows = Rows::default();
        self.shown.clear();
        self.field_notes.clear();
        self.rings.clear();
        self.forms.clear();
        self.form_of.clear();
        self.form_notes.clear();
        self.slots_shown.clear();
        (self.truncated, self.cut_at) = (false, None);
        self.pressed.clear();
        self.no_select = false;
        self.one_line = false;
        self.sel.begin_frame(window, cx);
        self.dialogs_wanted.clear();
        self.sweep_popovers();
        self.contain_begin();
        self.stops_begin();
        let focus = self.focus.get_or_insert_with(|| cx.focus_handle()).clone();
        let viewport = window.viewport_size().width.as_f32();
        self.width = self.width_of(&None).min(viewport).max(0.0);
        if !self.widths.borrow().contains_key(&None) {
            self.width = viewport;
        }
        self.start_budget();
        let body: Vec<AnyElement> = match self.rt.doc().root {
            Some(root) => self.children_of_list(&[root], &Frame::root(), window, cx),
            None => vec![],
        };
        self.frame_elements = self.built;
        self.wake_for_timers(cx);
        // Keep state for nodes that still exist; drop loop instances not rendered this frame.
        self.sync_dialogs(window, cx);
        self.stops_end(window, cx);
        self.focus_asked(window, cx);
        self.keep_held();
        let doc = self.rt.doc();
        // A dropped input comes back unmasked, so forget that it was masked.
        let held = &self.held;
        self.masked.retain(|k| held.contains_key(k));
        self.given.retain(|k, _| held.contains_key(k));
        self.tabs.retain(|k, _| doc.nodes.contains_key(&k.0));
        self.open.retain(|k, _| doc.nodes.contains_key(&k.0));
        self.heads.retain(|k, _| doc.nodes.contains_key(&k.0));
        (self.sel.links)
            .retain(|k, _| doc.nodes.contains_key(&k.0.0) && doc.nodes.contains_key(&k.1));
        self.tables.retain(|k, _| doc.nodes.contains_key(&k.0));
        self.charts.retain(|k, _| doc.nodes.contains_key(&k.0));
        self.expanded.retain(|k| doc.nodes.contains_key(&k.0));
        self.cut.retain(|k| doc.nodes.contains_key(&k.0));
        (self.widths.borrow_mut())
            .retain(|k, _| k.as_ref().is_none_or(|k| doc.nodes.contains_key(&k.0)));
        let theme = crate::style::tokens(cx);
        // A view taller than the pane scrolls; the wheel over it moves it.
        let root = div()
            .id("view")
            .overflow_y_scroll()
            .track_focus(&focus)
            .on_key_down(cx.listener(Self::key_down))
            .on_action(cx.listener(Self::copy_text))
            // Before any element sees the press: a followed link counts for one release only.
            .capture_any_mouse_down(cx.listener(|this, _, _, _| this.followed_at = None))
            .on_mouse_down(
                ui::MouseButton::Left,
                cx.listener(|this, _, window, cx| this.pressed_in(window, cx)),
            )
            .relative()
            .child(self.measure(None, cx))
            .size_full()
            .bg(theme.background)
            .text_color(theme.foreground)
            .font_family(theme.font_family.clone());
        let root = (root.children(self.budget_notice(cx)))
            .children(body)
            .into_any_element();
        let root = self.contain_root(root, window, cx);
        self.build_us = self.clock.elapsed_us();
        root
    }
}
