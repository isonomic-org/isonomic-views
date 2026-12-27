// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The search field of a contained `Combobox` or multiple `Select` (see `contain_parts.rs`):
//! above the options, it takes the focus when the list opens, and what is typed in it narrows
//! the options to those whose label holds it, in any case; the keys start on the first option
//! left. Up and Down move along the options left, Enter picks the one the keys are on (and
//! nothing when none is left) and Escape closes the list; Space, Home and End stay in the
//! field. Each opening starts with an empty field. When Escape or a press beside the list
//! closes it, the focus goes back to the button that opened it.

use std::collections::HashMap;

use ui::{
    AnyElement, App, AppContext, Context, Entity, FocusHandle, IntoElement, ParentElement, Styled,
    Subscription, Window,
    component::{
        input::{Input, InputEvent, InputState},
        label::Label,
        v_flex,
    },
    div,
};

use crate::{ViewPane, contain_parts::UNSET, pane::StateKey, style};

/// What the field says while it is empty, and the name it is read out by.

/// The search field of the open list of `key`.
pub(crate) struct Search {
    key: StateKey,
    field: Entity<InputState>,
    _sub: Subscription,
}

/// The focus of each list opener that takes it back, and the one whose list the last frame
/// drew open.
#[derive(Default)]
pub(crate) struct Openers {
    map: HashMap<StateKey, FocusHandle>,
    pub back: Option<FocusHandle>,
}

impl Openers {
    /// At the start of a frame: forget the openers whose node is gone, and the open one.
    pub fn begin(&mut self, kept: &dyn Fn(&StateKey) -> bool) {
        self.map.retain(|k, _| kept(k));
        self.back = None;
    }
}

/// Whether an option labelled `label` is left by the search `query`.
pub(crate) fn matches(label: &str, query: &str) -> bool {
    let query = query.trim().to_lowercase();
    query.is_empty() || label.to_lowercase().contains(&query)
}

impl ViewPane {
    /// How many rows the open contained list drew, the rules between them included. For
    /// tests.
    #[doc(hidden)]
    pub fn contained_rows(&self) -> usize {
        self.contain.rows.len()
    }

    /// The text in the open list's search field, if it has one. For tests.
    #[doc(hidden)]
    pub fn contained_search_text(&self, cx: &App) -> Option<String> {
        let s = self.contain.search.as_ref()?;
        Some(s.field.read(cx).value().to_string())
    }

    /// The row of the open contained list the keys are on. For tests.
    #[doc(hidden)]
    pub fn contained_active(&self) -> usize {
        self.contain.active
    }

    /// Whether the open list's search field holds a search.
    pub(crate) fn searching(&self, cx: &App) -> bool {
        self.contained_search_text(cx)
            .is_some_and(|t| !t.trim().is_empty())
    }

    /// The focus of the opener `key`, which its list gives back when it closes; `open` notes
    /// that its list is drawn open this frame.
    pub(crate) fn opener_focus(
        &mut self,
        key: &StateKey,
        open: bool,
        cx: &mut Context<Self>,
    ) -> FocusHandle {
        let f = self
            .contain
            .openers
            .map
            .entry(key.clone())
            .or_insert_with(|| cx.focus_handle())
            .clone();
        if open {
            self.contain.openers.back = Some(f.clone());
        }
        f
    }

    /// After the popups from `depth` on closed, when that was a list drawn open in the last
    /// frame and nothing it was opened from: the focus goes back to its opener. True when it
    /// did.
    pub(crate) fn opener_back(
        &mut self,
        depth: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.contain.list.is_some() || depth != self.contain.list_depth {
            return false;
        }
        let Some(f) = self.contain.openers.back.take() else {
            return false;
        };
        f.focus(window, cx);
        true
    }

    /// The search field of the open list of `key`, made (and given the focus) the first time
    /// the list is drawn after it opened, and what it holds.
    pub(crate) fn list_search(
        &mut self,
        key: &StateKey,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> (Entity<InputState>, String) {
        if let Some(s) = self.contain.search.as_ref().filter(|s| s.key == *key) {
            let field = s.field.clone();
            let query = field.read(cx).value().to_string();
            return (field, query);
        }
        let field =
            cx.new(|cx| InputState::new(window, cx).placeholder(crate::reader::word("search")));
        let sub = cx.subscribe_in(&field, window, |this, _, ev: &InputEvent, _, cx| {
            if let InputEvent::Change = ev {
                // The keys start again on the first option left.
                this.contain.active = UNSET;
                cx.notify();
            }
        });
        field.update(cx, |f, cx| f.focus(window, cx));
        self.contain.search = Some(Search {
            key: key.clone(),
            field: field.clone(),
            _sub: sub,
        });
        (field, String::new())
    }

    /// What goes above the options of a list with a search field: the field, and under it
    /// `empty` when no option is left.
    pub(crate) fn search_head(
        &self,
        field: &Entity<InputState>,
        empty: Option<String>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        self.menu_inside(field, cx);
        let muted = style::tokens(cx).muted_foreground;
        v_flex()
            .gap_1()
            .pb_1()
            .child(Input::new(field).accessibility_label(crate::reader::word("search")))
            .children(empty.map(|none| {
                div()
                    .px_2()
                    .py_1()
                    .child(Label::new(none).text_sm().text_color(muted))
            }))
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::matches;

    #[test]
    fn a_search_keeps_the_labels_that_hold_it_in_any_case() {
        assert!(matches("North", ""));
        assert!(matches("North", "  "));
        assert!(matches("North", "OR"));
        assert!(matches("South-east", "h-e"));
        assert!(!matches("West", "north"));
    }
}
