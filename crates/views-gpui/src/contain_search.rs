// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The search field of a contained `Combobox` (see `contain_parts.rs`): above the options, it
//! takes the focus when the list opens, and what is typed in it narrows the options to those
//! whose label holds it, in any case. Up and Down move along the options left, Enter picks
//! the one the keys are on and Escape closes the list; Space, Home and End stay in the field.
//! Each opening starts with an empty field.

use ui::{
    AnyElement, AppContext, Context, Entity, IntoElement, ParentElement, Styled, Subscription,
    Window,
    component::{
        input::{Input, InputEvent, InputState},
        label::Label,
        v_flex,
    },
    div,
};

use crate::{ViewPane, contain_parts::UNSET, pane::StateKey, style};

/// What the field says while it is empty, and the name it is read out by.
const PLACEHOLDER: &str = "Search";

/// The search field of the open list of `key`.
pub(crate) struct Search {
    key: StateKey,
    field: Entity<InputState>,
    _sub: Subscription,
}

/// Whether an option labelled `label` is left by the search `query`.
pub(crate) fn matches(label: &str, query: &str) -> bool {
    let query = query.trim().to_lowercase();
    query.is_empty() || label.to_lowercase().contains(&query)
}

impl ViewPane {
    /// How many rows the open contained list drew, the rules between them included. For
    /// tests.
    pub fn contained_rows(&self) -> usize {
        self.contain.rows.len()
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
        let field = cx.new(|cx| InputState::new(window, cx).placeholder(PLACEHOLDER));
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
            .child(Input::new(field).accessibility_label(PLACEHOLDER))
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
