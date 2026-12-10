// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! A table's rows by keyboard. A table with `onRowClick` takes the keyboard focus; Up and Down
//! move between the rows the filter kept, Home and End go to the first and the last (turning
//! the page when the row is on another), and Enter runs `onRowClick` with the row as `event`.
//! The row is kept by its instance, which follows the row's `key`, so it stays on its row as
//! rows stream in, move or change; when it goes, the row now in its place takes over.

use ui::{Context, FocusHandle, KeyDownEvent};
use views_expr::Value;
use views_ir::NodeId;
use views_runtime::{Frame, Inst};

use crate::{ViewPane, pane::StateKey, table::TableState};

/// The place in `seq` (the rows kept, in the order shown) of the row the keys move from: the
/// row kept from before, found by its instance; else the row now at its old place; else, while
/// the table has the focus, the first row on the page.
pub(crate) fn cursor_at(
    st: &TableState,
    seq: &[Inst],
    focused: bool,
    first: usize,
) -> Option<usize> {
    let last = seq.len().checked_sub(1)?;
    match &st.cursor {
        Some(c) => Some(
            seq.iter()
                .position(|x| x == c)
                .unwrap_or(st.cursor_at.min(last)),
        ),
        None => focused.then_some(first.min(last)),
    }
}

impl ViewPane {
    /// The focus of the table `key`; one Tab stop for the whole table. The map is shared with
    /// accordion headers, whose nodes are never tables.
    pub(crate) fn table_focus(&mut self, key: &StateKey, cx: &mut Context<Self>) -> FocusHandle {
        (self.heads)
            .entry(key.clone())
            .or_insert_with(|| cx.focus_handle().tab_stop(true))
            .clone()
    }

    /// Act on a key pressed while the table has the focus; whether it was one of its keys.
    pub(crate) fn table_key(
        &mut self,
        id: NodeId,
        frame: &Frame,
        ev: &KeyDownEvent,
        cx: &mut Context<Self>,
    ) -> bool {
        let m = ev.keystroke.modifiers;
        if m.control || m.alt || m.platform || m.shift {
            return false;
        }
        let Some(st) = self.tables.get_mut(&self.key(id, frame)) else {
            return false;
        };
        let Some(last) = st.seq.len().checked_sub(1) else {
            return false;
        };
        let now = st
            .cursor
            .as_ref()
            .and_then(|c| st.seq.iter().position(|x| x == c));
        let to = match ev.keystroke.key.as_str() {
            "up" => now.map_or(0, |n| n.saturating_sub(1)),
            "down" => now.map_or(0, |n| (n + 1).min(last)),
            "home" => 0,
            "end" => last,
            "enter" => {
                // With no current row, Enter is still the table's: it does nothing.
                let Some(inst) = now.map(|n| st.seq[n].clone()) else {
                    return true;
                };
                let rows = self.rt.row_frames(id, frame);
                if let Some(rf) = rows.into_iter().find(|f| f.inst == inst) {
                    let ev = rf.item().cloned().unwrap_or(Value::Null);
                    self.fire(id, "onRowClick", &rf, ev, cx);
                }
                return true;
            }
            _ => return false,
        };
        st.cursor = Some(st.seq[to].clone());
        st.cursor_at = to;
        // A row on another page turns to its page.
        let start = match to.checked_div(st.size) {
            Some(page) => {
                st.page = page;
                page * st.size
            }
            None => 0,
        };
        if let Some(scroll) = &st.scroll {
            scroll.scroll_to_item(to - start);
        }
        true
    }

    /// The position in `rows` of the row the keys move from in the `Table` node `id` (first
    /// instance), and whether its focus ring showed in the last frame. For tests.
    #[doc(hidden)]
    pub fn table_cursor(&self, id: NodeId) -> Option<(usize, bool)> {
        self.tables
            .iter()
            .filter(|((n, _), st)| *n == id && st.last.is_some())
            .min_by(|a, b| a.0.1.cmp(&b.0.1))
            .and_then(|(_, st)| st.cursor_row)
    }

    /// The text of each totals cell the `Table` node `id` drew in the last frame (first
    /// instance); None without a totals row. For tests.
    #[doc(hidden)]
    pub fn table_totals(&self, id: NodeId) -> Option<Vec<String>> {
        self.tables
            .iter()
            .filter(|((n, _), st)| *n == id && st.last.is_some())
            .min_by(|a, b| a.0.1.cmp(&b.0.1))
            .and_then(|(_, st)| st.totals.clone())
    }
}
