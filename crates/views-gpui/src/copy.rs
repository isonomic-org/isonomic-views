// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Copy and select all for the text of a view. Each selectable text records what it drew in
//! the last paint, and where it sits when it is a table cell, so copy can give a table's rows
//! as lines with a tab between cells; select all marks every selectable text of the view.

use std::{cell::RefCell, collections::HashMap, rc::Rc};

use ui::{
    App, ClipboardItem, Context, EntityId, FocusHandle, KeyDownEvent, SharedString, Window,
    base::{TextSelection, TextSelectionHandle, input::Copy},
};

use crate::{ViewPane, inline::LinkAt, pane::StateKey};

/// Where a text sits in a table: the table's instance, the row as drawn (the header first,
/// the totals last) and the column.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct CellAt {
    pub table: StateKey,
    pub row: usize,
    pub col: usize,
}

impl CellAt {
    pub fn new(table: &StateKey, row: usize, col: usize) -> Self {
        Self {
            table: table.clone(),
            row,
            col,
        }
    }
}

/// One selectable text as the last paint drew it.
pub(crate) struct Painted {
    pub handle: TextSelectionHandle,
    /// The text it drew.
    pub text: SharedString,
    pub cell: Option<CellAt>,
    /// The part of its text that is selected, empty when none is.
    pub selected: String,
    /// Whether a link in it drew its focus ring.
    pub ring: bool,
}

/// What the texts of a view share with the pane.
pub(crate) type PaintedTexts = Rc<RefCell<Vec<Painted>>>;

#[derive(Default)]
pub(crate) struct SelState {
    /// The selectable texts in the order they painted, which is the order they are read.
    pub painted: PaintedTexts,
    /// Set while a table cell is drawn: the texts in it are that cell's.
    pub cell_at: Option<CellAt>,
    /// The keyboard focus of each link inside a paragraph.
    pub links: HashMap<LinkAt, FocusHandle>,
    /// The focus of each link range of the paragraph being drawn, for its text to take.
    pub next_links: Vec<(std::ops::Range<usize>, FocusHandle)>,
    /// What is copied in place of each range of the paragraph being drawn (a formula's
    /// room), for its text to take.
    pub next_swaps: Vec<(std::ops::Range<usize>, SharedString)>,
}

impl SelState {
    /// A new frame paints its texts again. When selected text that held an end of the
    /// selection is not drawn again (a row removed from a list, an item replaced), the
    /// selection clears, so it never lands on other text in its place. Selected text between
    /// the ends that leaves (a hidden `If`) drops out of the selection on its own.
    pub fn begin_frame(&mut self, window: &mut Window, cx: &mut App) {
        let before: Vec<(EntityId, SharedString)> = (self.painted.borrow_mut().drain(..))
            .filter(|p| !p.selected.is_empty())
            .map(|p| (p.handle.entity_id(), p.text))
            .collect();
        let ends: Vec<(EntityId, SharedString)> =
            (before.first().into_iter().chain(before.last()).cloned()).collect();
        if ends.is_empty() {
            return;
        }
        // Once this frame has painted, what it drew is known. A text still drawn in its
        // place may have grown at its end.
        let painted = self.painted.clone();
        window.defer(cx, move |window, cx| {
            let gone = ends.iter().any(|(id, text)| {
                !(painted.borrow().iter())
                    .any(|p| p.handle.entity_id() == *id && p.text.starts_with(text.as_ref()))
            });
            if gone {
                TextSelection::clear(window, cx);
            }
        });
    }
}

/// The selected parts of `texts`, as the window's selection joins them: one line break
/// between texts, none after a part that already ends its line. With `cells`, the cells of
/// one table row are joined by tabs instead (one for each column passed over, so an empty
/// cell keeps its place), and a tab inside a cell is written as a space.
fn joined(texts: &[(Option<&CellAt>, &str)], cells: bool) -> String {
    let mut out = String::new();
    let mut prev: Option<&CellAt> = None;
    for &(cell, selected) in texts {
        let here = cell.filter(|_| cells);
        let same_row =
            matches!((prev, here), (Some(a), Some(b)) if a.table == b.table && a.row == b.row);
        if !out.is_empty() {
            match (prev, here) {
                (Some(a), Some(b)) if same_row && b.col > a.col => {
                    out.push_str(&"\t".repeat(b.col - a.col));
                }
                _ if same_row => out.push(' '),
                _ if !out.ends_with('\n') => out.push('\n'),
                _ => {}
            }
        }
        if here.is_some() {
            out.push_str(&selected.replace('\t', " "));
        } else {
            out.push_str(selected);
        }
        prev = here;
    }
    out
}

impl ViewPane {
    /// Copy while the view, or something in it, has the focus. A selection that takes in
    /// table cells is copied with a tab between the cells of a row and a line break between
    /// rows; any other goes on to the window's own copy. So does one that also takes in text
    /// the view does not draw itself, such as a `Markdown` body.
    pub(crate) fn copy_text(&mut self, _: &Copy, window: &mut Window, cx: &mut Context<Self>) {
        let text = {
            let painted = self.sel.painted.borrow();
            let picked: Vec<(Option<&CellAt>, &str)> = (painted.iter())
                .filter(|p| !p.selected.trim().is_empty())
                .map(|p| (p.cell.as_ref(), p.selected.as_str()))
                .collect();
            if !picked.iter().any(|p| p.0.is_some()) {
                cx.propagate();
                return;
            }
            let lines = joined(&picked, false);
            if lines.trim() != TextSelection::selected_text(window, cx).trim() {
                cx.propagate();
                return;
            }
            joined(&picked, true)
        };
        cx.write_to_clipboard(ClipboardItem::new_string(text.trim().to_string()));
    }

    /// The select-all shortcut (the platform key with A) while the view has the focus and no
    /// field that takes typing does: select every selectable text the view drew. Whether it
    /// was taken; with no selectable text it is not.
    pub(crate) fn select_all_key(
        &mut self,
        ev: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let (k, m) = (&ev.keystroke, ev.keystroke.modifiers);
        let secondary = if cfg!(target_os = "macos") {
            m.platform && !m.control
        } else {
            m.control && !m.platform
        };
        if k.key != "a" || !secondary || m.alt || m.shift || self.modal_open() {
            return false;
        }
        if self.typing_has_focus(window, cx) {
            return false;
        }
        self.select_all_text(window, cx)
    }

    /// Select every selectable text the view drew in the last frame; whether there was any.
    pub fn select_all_text(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let handles: Vec<TextSelectionHandle> = (self.sel.painted.borrow().iter())
            .map(|p| p.handle.clone())
            .collect();
        if handles.is_empty() {
            return false;
        }
        TextSelection::clear(window, cx);
        for h in handles {
            h.set_local_selection(true, cx);
        }
        window.refresh();
        true
    }

    /// Whether a link inside a paragraph drew its keyboard focus ring in the last frame.
    /// For tests.
    #[doc(hidden)]
    pub fn link_ring_shown(&self) -> bool {
        self.sel.painted.borrow().iter().any(|p| p.ring)
    }

    /// The `Link` inside a paragraph that has the keyboard focus, if one does. For tests.
    #[doc(hidden)]
    pub fn focused_link(&self, window: &Window) -> Option<views_ir::NodeId> {
        (self.sel.links.iter())
            .find(|(_, h)| h.is_focused(window))
            .map(|(k, _)| k.1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cells_of_a_row_join_by_tabs_and_rows_by_lines() {
        let key: StateKey = (1, views_runtime::Inst::default());
        let at = |row, col| CellAt {
            table: key.clone(),
            row,
            col,
        };
        let (a, b, c, d) = (at(0, 0), at(0, 2), at(1, 1), at(1, 1));
        let texts = [
            (None, "before"),
            (Some(&a), "a\tb"),
            (Some(&b), "c"),
            (Some(&c), "d"),
            (Some(&d), "e"),
            (None, "after"),
        ];
        assert_eq!(joined(&texts, true), "before\na b\t\tc\nd e\nafter");
        assert_eq!(joined(&texts, false), "before\na\tb\nc\nd\ne\nafter");
    }
}
