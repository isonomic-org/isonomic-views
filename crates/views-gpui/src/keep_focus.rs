//! Focus that outlives its control: when the control that has the focus goes from the
//! view, by an edit, a stream or an `if`, the focus moves to the control that took its
//! place in the tab order, so the keyboard does not fall back to the start of the window.

use std::collections::{HashMap, HashSet};

use ui::{Context, FocusHandle, Window};
use views_ir::NodeId;

use crate::pane::{StateKey, ViewPane};

/// The focus of each button the pane draws, and the order the last two frames drew them.
#[derive(Default)]
pub(crate) struct Stops {
    handles: HashMap<StateKey, FocusHandle>,
    /// This frame's buttons, in the order they were built, which is the tab order.
    order: Vec<StateKey>,
    last: Vec<StateKey>,
    /// Buttons inside dialog or menu content, which may be built outside the pane's frame
    /// and keep the focus by their own rules: kept while their node lives, never moved from.
    inside: HashSet<StateKey>,
    /// The element `focus(key)` named, to take the focus once this frame has drawn it.
    pub(crate) aim: Option<views_ir::NodeId>,
    /// The element `scrollTo(key)` or `focus(key)` named, to bring into sight once this
    /// frame has laid it out (see `reveal.rs`).
    pub(crate) reveal: Option<views_ir::NodeId>,
    /// The scroll of the pane, and of each scroll area this frame drew, by node.
    pub(crate) root: ui::ScrollHandle,
    pub(crate) areas: Vec<(views_ir::NodeId, ui::ScrollHandle)>,
}

impl ViewPane {
    /// The focus of the button at `key`, the same handle every frame it is drawn.
    pub(crate) fn stop_focus(&mut self, key: StateKey, cx: &mut Context<Self>) -> FocusHandle {
        let handle = (self.stops.handles.entry(key.clone()))
            .or_insert_with(|| cx.focus_handle())
            .clone();
        if self.in_dialog {
            self.stops.inside.insert(key);
        } else {
            self.stops.order.push(key);
        }
        handle
    }

    /// Start a frame: the last frame's buttons become the ones to compare with.
    pub(crate) fn stops_begin(&mut self) {
        self.stops.last = std::mem::take(&mut self.stops.order);
        self.stops.areas.clear();
    }

    /// End a frame: if the button with the focus was not drawn, give the focus to the next
    /// button the last frame drew that this one drew too, or else the one before it.
    pub(crate) fn stops_end(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // A frame cut short by the budget did not draw everything: nothing went.
        if self.truncated {
            return;
        }
        self.take_aim(window, cx);
        let doc = self.rt.doc();
        let Stops {
            handles,
            order,
            last,
            inside,
            ..
        } = &mut self.stops;
        inside.retain(|k| doc.nodes.contains_key(&k.0));
        let gone = |k: &StateKey| !order.contains(k) && !inside.contains(k);
        let focused = last
            .iter()
            .position(|k| gone(k) && handles.get(k).is_some_and(|h| h.is_focused(window)));
        if let Some(at) = focused {
            let after = last[at + 1..].iter();
            let before = last[..at].iter().rev();
            if let Some(next) = after.chain(before).find(|k| !gone(k)) {
                handles[next].clone().focus(window, cx);
            }
        }
        handles.retain(|k, _| !gone(k));
    }

    /// Give the focus to what `focus(key)` named: the first control this frame drew at that
    /// element or inside it, a field before a button. A target this frame did not draw (in a
    /// closed tab, a hidden branch) takes nothing.
    fn take_aim(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(target) = self.stops.aim.take() else {
            return;
        };
        let doc = self.rt.doc();
        let at = |id: NodeId| id == target || doc.ancestors(id).any(|a| a.id == target);
        let field = (self.held.iter())
            .filter(|(k, _)| at(k.0))
            .min_by_key(|(k, _)| k.0)
            .and_then(|(_, held)| crate::keys::slot_focus(&held.slot, cx));
        let button = || {
            (self.stops.order.iter())
                .find(|k| at(k.0))
                .and_then(|k| self.stops.handles.get(k).cloned())
        };
        if let Some(h) = field.or_else(button) {
            h.focus(window, cx);
        }
    }
}
