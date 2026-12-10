// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The `Dialog` component: view content in a modal dialog over the window, open while its
//! bound value is true. The dialog is the library's; the pane keeps the list of the dialogs
//! it has open and builds their content, so state inside works as it does in the view.

use std::collections::HashSet;

use ui::{
    AnyElement, App, Context, ParentElement, Styled, WeakEntity, Window,
    component::{WindowExt, dialog::Dialog, v_flex},
    div,
};
use views_expr::Value;
use views_ir::NodeId;
use views_runtime::{Frame, Inst};

use crate::{ViewPane, pane::StateKey, style};

/// A dialog the pane has open.
pub(crate) struct OpenDialog {
    pub id: NodeId,
    pub frame: Frame,
    /// Component state its content used the last time it was built.
    pub seen: HashSet<StateKey>,
}

impl OpenDialog {
    fn is(&self, id: NodeId, inst: &Inst) -> bool {
        self.id == id && self.frame.inst == *inst
    }
}

impl ViewPane {
    /// A `Dialog` node met while drawing: it takes no room, and is wanted open if its bound
    /// value is true. One inside the content of an open dialog is not looked at.
    pub(crate) fn dialog_met(&mut self, id: NodeId, frame: &Frame) {
        self.seen.insert(self.key(id, frame));
        if !self.in_dialog && self.flag(id, "bind", frame) {
            self.dialogs_wanted.push((id, frame.clone()));
        }
    }

    /// How many dialogs the pane has open. For tests and the report.
    #[doc(hidden)]
    pub fn open_dialogs(&self) -> usize {
        self.dialogs.len()
    }

    /// After a frame: open the dialogs whose value turned true and close those whose value
    /// turned false or whose node is gone. The window changes after the frame, when it is free.
    pub(crate) fn sync_dialogs(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let wanted = std::mem::take(&mut self.dialogs_wanted);
        // A frame cut short has not seen every node; it decides nothing.
        if self.truncated {
            return;
        }
        let pane = cx.entity().downgrade();
        let is_wanted = |d: &OpenDialog| wanted.iter().any(|(id, frame)| d.is(*id, &frame.inst));
        // The window closes its newest dialog, so everything above the first one that must go
        // goes with it; while a question is open above them, wait for its answer.
        if let Some(ix) = self.dialogs.iter().position(|d| !is_wanted(d))
            && !self.asked
        {
            let gone = self.dialogs.split_off(ix);
            for d in gone.iter().filter(|d| is_wanted(d)) {
                let _ = self.rt.write_bind(d.id, &d.frame, Value::Bool(false));
            }
            // A contained pane draws its dialogs itself, from the list.
            if self.contained() {
                self.focus_back(0, window, cx);
                cx.notify();
                return;
            }
            let (count, pane) = (gone.len(), pane.clone());
            window.defer(cx, move |window, cx| {
                for _ in 0..count {
                    window.close_dialog(cx);
                }
                let _ = pane.update(cx, |_, cx| cx.notify());
            });
            return;
        }
        for (id, frame) in wanted {
            if self.dialogs.iter().any(|d| d.is(id, &frame.inst)) {
                continue;
            }
            if !self.rt.open_dialog(id, &frame) {
                let pane = pane.clone();
                window.defer(cx, move |_, cx| {
                    let _ = pane.update(cx, |_, cx| cx.notify());
                });
                continue;
            }
            let inst = frame.inst.clone();
            self.dialogs.push(OpenDialog {
                id,
                frame,
                seen: HashSet::new(),
            });
            if self.contained() {
                self.popup_focus(&(id, inst), cx).focus(window, cx);
                cx.notify();
                continue;
            }
            let pane = pane.clone();
            window.defer(cx, move |window, cx| open(pane, id, inst, window, cx));
        }
    }

    /// The library's dialog filled with the node's title and content.
    fn dialog_body(
        &mut self,
        id: NodeId,
        inst: &Inst,
        dialog: Dialog,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Dialog {
        let Some(ix) = self.dialogs.iter().position(|d| d.is(id, inst)) else {
            return dialog;
        };
        let frame = self.dialogs[ix].frame.clone();
        // The content is built outside the pane's own frame: it gets its own record of the
        // state it used, and leaves the frame's flags as they were.
        let outer_seen = std::mem::take(&mut self.seen);
        let outer = (self.truncated, self.no_select, self.one_line);
        self.one_line = false;
        // A dialog is a surface of its own: its fields and buttons belong to no form around it.
        let outer_forms = std::mem::take(&mut self.forms);
        self.in_dialog = true;
        self.no_select = false;
        self.start_budget();
        let kids: Vec<AnyElement> = self.kids(id, &frame, window, cx);
        self.in_dialog = false;
        self.forms = outer_forms;
        (self.truncated, self.no_select, self.one_line) = outer;
        self.dialogs[ix].seen = std::mem::replace(&mut self.seen, outer_seen);

        let dismissible = !self.rt.has(id, "dismissible") || self.flag(id, "dismissible", &frame);
        let mut dialog = dialog
            .overlay_closable(dismissible)
            .keyboard(dismissible)
            .close_button(dismissible);
        dialog = match self.s(id, "size", &frame).as_deref() {
            Some("sm") => dialog.w(style::size(96)),
            Some("lg") => dialog.w(style::size(160)),
            _ => dialog,
        };
        if let Some(title) = self.s(id, "title", &frame).filter(|t| !t.is_empty()) {
            dialog = dialog.title(title);
        }
        let mut body = v_flex().w_full().gap_3();
        if let Some(text) = self.s(id, "description", &frame).filter(|t| !t.is_empty()) {
            let theme = style::tokens(cx);
            body = body.child(
                div()
                    .text_sm()
                    .text_color(theme.muted_foreground)
                    .child(text),
            );
        }
        let (pane, inst) = (cx.entity().downgrade(), inst.clone());
        dialog
            .on_close(move |_, _, cx| closed_by_reader(&pane, id, &inst, cx))
            .child(body.children(kids))
    }
}

fn open(pane: WeakEntity<ViewPane>, id: NodeId, inst: Inst, window: &mut Window, cx: &mut App) {
    window.open_dialog(cx, move |dialog, window, cx| {
        let mut dialog = Some(dialog);
        let built = pane.update(cx, |pane, cx| {
            dialog
                .take()
                .map(|dialog| pane.dialog_body(id, &inst, dialog, window, cx))
        });
        match (built, dialog) {
            (Ok(Some(built)), _) => built,
            (_, Some(dialog)) => dialog,
            _ => Dialog::new(cx),
        }
    });
}

/// The reader closed the dialog (close button, Escape, a press outside): state follows.
fn closed_by_reader(pane: &WeakEntity<ViewPane>, id: NodeId, inst: &Inst, cx: &mut App) {
    let _ = pane.update(cx, |pane, cx| closed(pane, id, inst, cx));
}

/// The reader closed the dialog of `id` in loop instance `inst`.
pub(crate) fn closed(pane: &mut ViewPane, id: NodeId, inst: &Inst, cx: &mut Context<ViewPane>) {
    let Some(ix) = pane.dialogs.iter().position(|d| d.is(id, inst)) else {
        return;
    };
    let closed = pane.dialogs.remove(ix);
    let _ = pane
        .rt
        .write_bind(closed.id, &closed.frame, Value::Bool(false));
    pane.fire(closed.id, "onClose", &closed.frame, Value::Null, cx);
}
