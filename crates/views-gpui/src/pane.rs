// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The view pane: owns the source, the runtime and per-node component state.

use std::{
    collections::{HashMap, HashSet},
    rc::Rc,
    time::Instant,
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

use crate::widgets::SelectEntity;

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
}

pub(crate) struct Held {
    pub slot: Slot,
    pub _subs: Vec<Subscription>,
}

/// Measures render time against the per-frame budget. Tests inject a fake.
pub trait FrameClock {
    fn start(&mut self);
    fn elapsed_us(&self) -> u64;
}

struct RealClock(Option<Instant>);

impl FrameClock for RealClock {
    fn start(&mut self) {
        self.0 = Some(Instant::now());
    }

    fn elapsed_us(&self) -> u64 {
        self.0.map_or(0, |t| t.elapsed().as_micros() as u64)
    }
}

/// A live view. Feed it source (all at once, streamed, or as edits); it renders native
/// components and keeps their state across updates, keyed by node ID.
pub struct ViewPane {
    pub(crate) artifact: Artifact,
    pub(crate) rt: Runtime,
    pub(crate) held: HashMap<StateKey, Held>,
    pub(crate) seen: HashSet<StateKey>,
    /// UI-only state: selected tab index and, once the reader has pressed one, the open
    /// accordion sections (by node), per instance.
    pub(crate) tabs: HashMap<StateKey, usize>,
    pub(crate) open: HashMap<StateKey, Vec<NodeId>>,
    /// The focus of each accordion section's header.
    pub(crate) heads: HashMap<StateKey, FocusHandle>,
    /// The link inside a paragraph that the pointer is over, and the one it is pressing.
    pub(crate) link_hover: Option<crate::inline::LinkAt>,
    pub(crate) link_down: Option<crate::inline::LinkAt>,
    /// Whether the subtree being drawn opted out of text selection.
    pub(crate) no_select: bool,
    /// Whether the subtree being drawn is inside `truncate`: its text keeps to one line.
    pub(crate) one_line: bool,
    /// Focus for the view as a whole: a drag over its text takes it, so copy reaches the view.
    pub(crate) focus: Option<FocusHandle>,
    /// Clamped texts the reader opened, and those the last paint found cut to fit.
    pub(crate) expanded: HashSet<StateKey>,
    pub(crate) cut: HashSet<StateKey>,
    /// Set while an expandable text is built: its text element reports whether it is cut.
    pub(crate) watch_cut: Option<crate::select::OnCut>,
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
    pub(crate) truncated: bool,
    /// Notifications and questions the last actions asked for, not yet shown.
    pub(crate) outbox: Vec<views_runtime::Effect>,
    /// Keeps notifications inside the window as it is resized.
    pub(crate) fit: Option<Subscription>,
    /// The buttons the reader clicked since the last frame.
    pub(crate) pressed: HashSet<StateKey>,
    /// Whether a question's dialog is open, and how many of each were shown.
    pub(crate) asked: bool,
    pub(crate) overlays: (u64, u64),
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
    /// The month pickers whose grid is open, each with the year it shows.
    pub(crate) months: HashMap<StateKey, i64>,
    /// The sort and page a reader picked in each table, and what it showed last.
    pub(crate) tables: HashMap<StateKey, crate::table::TableState>,
    pub(crate) slot_content: Option<Box<dyn crate::SlotContent>>,
    pub(crate) slots_shown: Vec<views_runtime::SlotRequest>,
    /// What each field showed around its control in the last frame.
    pub(crate) field_notes: crate::field::FieldNotes,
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
    /// Asks for a frame when the next timer of the view is due.
    pub(crate) wake: Option<ui::Task<()>>,
    frames: u64,
    build_us: u64,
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
            rt,
            held: HashMap::new(),
            seen: HashSet::new(),
            tabs: HashMap::new(),
            open: HashMap::new(),
            heads: HashMap::new(),
            link_hover: None,
            link_down: None,
            no_select: false,
            one_line: false,
            focus: None,
            expanded: HashSet::new(),
            cut: HashSet::new(),
            watch_cut: None,
            pictures: HashMap::new(),
            contain: crate::contain::Contain::new(required),
            markdown: HashMap::new(),
            shown: HashMap::new(),
            clock: Box::new(RealClock(None)),
            built: 0,
            truncated: false,
            outbox: Vec::new(),
            fit: None,
            pressed: HashSet::new(),
            asked: false,
            overlays: (0, 0),
            dialogs: Vec::new(),
            dialogs_wanted: Vec::new(),
            in_dialog: false,
            popped: HashSet::new(),
            popovers: HashMap::new(),
            popovers_met: HashSet::new(),
            months: HashMap::new(),
            tables: HashMap::new(),
            slot_content: None,
            slots_shown: Vec::new(),
            wake: None,
            field_notes: Default::default(),
            masked: HashSet::new(),
            given: HashMap::new(),
            width: 0.0,
            widths: Default::default(),
            forms: Vec::new(),
            form_of: Default::default(),
            form_notes: Default::default(),
            frames: 0,
            build_us: 0,
        }
    }

    #[doc(hidden)]
    /// Replace the render clock (tests).
    pub fn set_clock(&mut self, clock: Box<dyn FrameClock>) {
        self.clock = clock;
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
        self.refresh(cx);
        p
    }

    /// Replace the whole source. Nodes that are still there keep their IDs and state.
    pub fn set_source(&mut self, source: &str, cx: &mut Context<Self>) -> Vec<Patch> {
        let p = self.artifact.replace_source(source.to_string());
        self.refresh(cx);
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
        self.refresh(cx);
        Ok(p)
    }

    fn refresh(&mut self, cx: &mut Context<Self>) {
        self.rt.set_doc(self.artifact.doc().clone());
        cx.notify();
    }

    /// Everything wrong with the view: parse and limit problems, catalog checks, and runtime
    /// errors. While the view streams in, catalog checks of the nodes still arriving wait.
    pub fn diagnostics(&self) -> Vec<Diagnostic> {
        let mut d = views_catalog::validate_artifact(&self.artifact);
        d.extend(self.rt.diagnostics());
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
    /// The entity holding a slider's state, if that node is rendered.
    pub fn slider(&self, id: NodeId) -> Option<Entity<SliderState>> {
        self.held
            .iter()
            .find(|((n, _), _)| *n == id)
            .and_then(|(_, h)| match &h.slot {
                Slot::Slider(e) => Some(e.clone()),
                _ => None,
            })
    }

    #[doc(hidden)]
    /// The entity holding a text or number input's state.
    pub fn input(&self, id: NodeId) -> Option<Entity<InputState>> {
        self.held
            .iter()
            .find(|((n, _), _)| *n == id)
            .and_then(|(_, h)| match &h.slot {
                Slot::Input(e) | Slot::Number(e) => Some(e.clone()),
                _ => None,
            })
    }

    #[doc(hidden)]
    /// The entity holding the digits of a `CodeInput` (its first instance).
    pub fn code(&self, id: NodeId) -> Option<Entity<ui::component::input::OtpState>> {
        self.held
            .iter()
            .find(|((n, _), _)| *n == id)
            .and_then(|(_, h)| match &h.slot {
                Slot::Code(e, ..) => Some(e.clone()),
                _ => None,
            })
    }

    #[doc(hidden)]
    /// The entity holding the state of a `Combobox` or of a `Select` that takes several.
    pub fn combobox(&self, id: NodeId) -> Option<Entity<crate::widgets::ComboEntity>> {
        self.held
            .iter()
            .find(|((n, _), _)| *n == id)
            .and_then(|(_, h)| match &h.slot {
                Slot::Combo(e, _) => Some(e.clone()),
                _ => None,
            })
    }

    #[doc(hidden)]
    /// The entity holding a date picker's state.
    pub fn date_picker(&self, id: NodeId) -> Option<Entity<DatePickerState>> {
        self.held
            .iter()
            .find(|((n, _), _)| *n == id)
            .and_then(|(_, h)| match &h.slot {
                Slot::Date(e, ..) => Some(e.clone()),
                _ => None,
            })
    }

    #[doc(hidden)]
    /// The entity holding a time picker's state.
    pub fn time_picker(&self, id: NodeId) -> Option<Entity<TimePickerState>> {
        self.held
            .iter()
            .find(|((n, _), _)| *n == id)
            .and_then(|(_, h)| match &h.slot {
                Slot::Time(e, _) => Some(e.clone()),
                _ => None,
            })
    }

    #[doc(hidden)]
    /// The entity holding a multi-line input's state.
    pub fn text_area(&self, id: NodeId) -> Option<Entity<TextareaState>> {
        self.held
            .iter()
            .find(|((n, _), _)| *n == id)
            .and_then(|(_, h)| match &h.slot {
                Slot::Area(e) => Some(e.clone()),
                _ => None,
            })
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

    #[doc(hidden)]
    /// The last frame ran out of its time budget and skipped part of the view.
    pub fn truncated(&self) -> bool {
        self.truncated
    }

    #[doc(hidden)]
    pub fn frames(&self) -> u64 {
        self.frames
    }

    #[doc(hidden)]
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
        self.rt.sync();
        self.seen.clear();
        self.shown.clear();
        self.field_notes.clear();
        self.forms.clear();
        self.form_of.clear();
        self.form_notes.clear();
        self.slots_shown.clear();
        self.truncated = false;
        self.pressed.clear();
        self.no_select = false;
        self.one_line = false;
        self.dialogs_wanted.clear();
        self.sweep_popovers();
        self.contain_begin();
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
        self.wake_for_timers(cx);
        // Keep state for nodes that still exist; drop loop instances not rendered this frame.
        self.sync_dialogs(window, cx);
        let doc = self.rt.doc();
        let (seen, dialogs, popovers) = (&self.seen, &self.dialogs, &self.popovers);
        let live = |k: &StateKey| {
            doc.nodes.contains_key(&k.0)
                && (k.1.0.is_empty()
                    || seen.contains(k)
                    || dialogs.iter().any(|d| d.seen.contains(k))
                    || popovers.values().any(|p| p.contains(k)))
        };
        self.held.retain(|k, _| live(k));
        self.markdown.retain(|k, _| live(k));
        self.rt
            .keep_text_images(|id, inst| live(&(id, inst.clone())));
        // A dropped input comes back unmasked, so forget that it was masked.
        let held = &self.held;
        self.masked.retain(|k| held.contains_key(k));
        self.given.retain(|k, _| held.contains_key(k));
        self.tabs.retain(|k, _| doc.nodes.contains_key(&k.0));
        self.open.retain(|k, _| doc.nodes.contains_key(&k.0));
        self.heads.retain(|k, _| doc.nodes.contains_key(&k.0));
        self.tables.retain(|k, _| doc.nodes.contains_key(&k.0));
        self.expanded.retain(|k| doc.nodes.contains_key(&k.0));
        self.cut.retain(|k| doc.nodes.contains_key(&k.0));
        (self.widths.borrow_mut())
            .retain(|k, _| k.as_ref().is_none_or(|k| doc.nodes.contains_key(&k.0)));
        let theme = crate::style::tokens(cx);
        // A view taller than the pane scrolls; the wheel over it moves it.
        let mut root = div()
            .id("view")
            .overflow_y_scroll()
            .track_focus(&focus)
            .on_key_down(cx.listener(Self::key_down))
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
        if self.truncated {
            root = root.child(
                div()
                    .px_2()
                    .py_1()
                    .text_xs()
                    .text_color(theme.warning)
                    .child("This view took too long to draw; part of it is hidden."),
            );
        }
        let root = root.children(body).into_any_element();
        let root = self.contain_root(root, window, cx);
        self.build_us = self.clock.elapsed_us();
        root
    }
}
