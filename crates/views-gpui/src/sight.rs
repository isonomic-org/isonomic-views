// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! An open popover follows its button: when the button is drawn wholly out of sight (the view
//! scrolled it away, or what came in above pushed it past the edge of a scrolling box or of
//! the pane), the popover closes, as a press outside it would close it.

use std::{cell::Cell, rc::Rc};

use ui::{AnyElement, Context, IntoElement, ParentElement, Styled, Window, canvas, div};

use crate::ViewPane;

/// What happens when the watched opener is out of sight.
pub(crate) type Hidden = Rc<dyn Fn(&mut ViewPane, &mut Window, &mut Context<ViewPane>)>;

impl ViewPane {
    /// `el`, watched: once a frame draws it with no part inside what its boxes show,
    /// `hidden` runs, after that frame.
    pub(crate) fn watch_sight(
        &self,
        el: AnyElement,
        hidden: Hidden,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pane = cx.entity().downgrade();
        let fired = Rc::new(Cell::new(false));
        div()
            .relative()
            .child(el)
            .child(
                canvas(
                    move |b, window, cx| {
                        let seen = window.content_mask().bounds.intersect(&b);
                        if !seen.is_empty() || fired.replace(true) {
                            return;
                        }
                        let (pane, hidden) = (pane.clone(), hidden.clone());
                        window.defer(cx, move |window, cx| {
                            let _ = pane.update(cx, |p, cx| hidden(p, window, cx));
                        });
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
            )
            .into_any_element()
    }
}
