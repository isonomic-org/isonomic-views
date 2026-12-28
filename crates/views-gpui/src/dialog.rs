// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The `Dialog` component: view content in a modal dialog over the window, open while its
//! bound value is true. The dialog is the library's; the pane keeps the list of the dialogs
//! it has open and builds their content, so state inside works as it does in the view.

use std::{cell::Cell, collections::HashSet, rc::Rc};

use ui::{
    AnyElement, App, Context, FocusHandle, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, TestSupportExt, WeakEntity, WeakFocusHandle, Window,
    canvas,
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
    /// What had the focus when it opened, which gets it back when it closes.
    pub back: Option<WeakFocusHandle>,
    /// The focus of its content, and whether the focus is still to be moved into it once the
    /// content has been drawn (`painted`).
    pub body: FocusHandle,
    pub enter: bool,
    pub painted: Rc<Cell<bool>>,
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
                self.shut(d.id, &d.frame, cx);
            }
            // A contained pane draws its dialogs itself, from the list, and any pane draws
            // its sheets.
            let windowed = gone.iter().filter(|d| !self.pane_drawn(d.id)).count();
            if self.contained() || windowed == 0 {
                let back = gone.first().and_then(|d| d.back.clone());
                self.dialog_focus_back(back, window, cx);
                cx.notify();
                return;
            }
            let (count, pane) = (windowed, pane.clone());
            // The focus goes back to what had it when the lowest of them opened.
            let back = self.back_target(gone.first().and_then(|d| d.back.clone()), window);
            window.defer(cx, move |window, cx| {
                for _ in 0..count {
                    window.close_dialog(cx);
                }
                // After the window has let go of the dialog's focus.
                if let Some(f) = back {
                    window.defer(cx, move |window, cx| f.focus(window, cx));
                }
                let _ = pane.update(cx, |_, cx| cx.notify());
            });
            return;
        }
        for (id, frame) in wanted {
            if self.dialogs.iter().any(|d| d.is(id, &frame.inst)) {
                continue;
            }
            // A gallery's viewer shows pictures the host already gave; it asks nothing.
            let viewer = self.rt.doc().node(id).is_some_and(|n| n.is("Gallery"));
            if !viewer && !self.rt.open_dialog(id, &frame) {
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
                back: window.focused(cx).map(|h| h.downgrade()),
                body: cx.focus_handle(),
                enter: true,
                painted: Rc::default(),
            });
            if self.contained() || self.pane_drawn(id) {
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
        // A window's dialogs are built after every pane has drawn: read them in this pane's
        // own words and locale, not those of the pane drawn last.
        crate::reader::set(self.rt.words(), self.rt.locale());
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
        let footer = self.dialog_footer(id, &frame, window, cx);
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
        let body = self.dialog_content(ix, body.children(kids), cx);
        let (pane, inst) = (cx.entity().downgrade(), inst.clone());
        if let Some(footer) = footer {
            dialog = dialog.footer(footer);
        }
        dialog
            .on_close(move |_, window, cx| closed_by_reader(&pane, id, &inst, window, cx))
            .child(body)
    }

    /// The children of a dialog's `DialogFooter`s, in a row at the end: drawn below the
    /// dialog's scrolling content, so they stay in place.
    pub(crate) fn dialog_footer(
        &mut self,
        id: NodeId,
        frame: &Frame,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let doc = self.rt.doc();
        let feet: Vec<NodeId> = doc
            .node(id)?
            .children
            .iter()
            .copied()
            .filter(|k| doc.node(*k).is_some_and(|n| n.is("DialogFooter")))
            .collect();
        if feet.is_empty() {
            return None;
        }
        let mut kids = Vec::new();
        for f in feet {
            kids.extend(self.kids(f, frame, window, cx));
        }
        Some(
            ui::component::h_flex()
                .id(self.eid_as("df", id, frame))
                .test_support()
                .role(ui::Role::Group)
                .w_full()
                .flex_wrap()
                .justify_end()
                .gap_2()
                .children(kids)
                .into_any_element(),
        )
    }

    /// The content of the open dialog `ix`, which takes the focus once it has been drawn.
    pub(crate) fn dialog_content(
        &self,
        ix: usize,
        body: ui::Div,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(d) = self.dialogs.get(ix) else {
            return body.into_any_element();
        };
        let (painted, pane) = (d.painted.clone(), cx.entity().downgrade());
        body.track_focus(&d.body)
            .child(
                canvas(
                    move |_, window, cx| {
                        // Drawn for the first time: the next frame moves the focus in.
                        if !painted.replace(true) {
                            let pane = pane.clone();
                            window.defer(cx, move |_, cx| {
                                let _ = pane.update(cx, |_, cx| cx.notify());
                            });
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .size_0(),
            )
            .into_any_element()
    }

    /// Before a frame: once the newest dialog's content has been drawn, the focus goes to its
    /// first control, or stays on the dialog itself when it has none.
    pub(crate) fn enter_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let n = self.dialogs.len();
        for d in self.dialogs.iter_mut().take(n.saturating_sub(1)) {
            d.enter = false;
        }
        let Some(d) = self.dialogs.last_mut() else {
            return;
        };
        if !d.enter || !d.painted.get() {
            return;
        }
        d.enter = false;
        let body = d.body.clone();
        if body.contains_focused(window, cx) && !body.is_focused(window) {
            return;
        }
        let key = (d.id, d.frame.inst.clone());
        let before = window.focused(cx);
        body.focus(window, cx);
        window.focus_next(cx);
        if body.contains_focused(window, cx) && !body.is_focused(window) {
            return;
        }
        if self.contained() || self.pane_drawn(key.0) {
            self.popup_focus(&key, cx).focus(window, cx);
        } else if let Some(f) = before {
            f.focus(window, cx);
        }
    }

    /// Over the window, after dialogs closed: `back`, if it is still drawn and no dialog is
    /// left open or it lies in the content of the one on top. Else the window's own choice
    /// stands (it gives the focus to what had it when the dialog on top was left).
    fn back_target(&self, back: Option<WeakFocusHandle>, window: &Window) -> Option<FocusHandle> {
        let h = back?.upgrade()?;
        match self.dialogs.last() {
            Some(top) if !top.body.contains(&h, window) => None,
            _ => Some(h),
        }
    }

    /// In a contained pane, after a dialog closed: the focus goes back to what had it when the
    /// dialog opened, if that is still drawn and not under a dialog still open; else to the
    /// dialog on top, else to the pane.
    pub(crate) fn dialog_focus_back(
        &mut self,
        back: Option<WeakFocusHandle>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let back = back.and_then(|h| h.upgrade());
        let top = self
            .dialogs
            .last()
            .map(|d| (d.id, d.frame.inst.clone()))
            .map(|k| self.popup_focus(&k, cx));
        match back {
            Some(h) if top.is_none_or(|t| t.contains(&h, window)) => h.focus(window, cx),
            _ => self.focus_back(0, window, cx),
        }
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
/// The focus goes back to what had it when the dialog opened, once the window has let go of
/// the dialog's focus (the window would give it back only after its closing transition).
fn closed_by_reader(
    pane: &WeakEntity<ViewPane>,
    id: NodeId,
    inst: &Inst,
    window: &mut Window,
    cx: &mut App,
) {
    let back = pane.update(cx, |pane, cx| {
        let back = closed(pane, id, inst, cx);
        pane.back_target(back, window)
    });
    if let Ok(Some(f)) = back {
        window.defer(cx, move |window, cx| f.focus(window, cx));
    }
}

/// The reader closed the dialog of `id` in loop instance `inst`; what had the focus when it
/// opened.
pub(crate) fn closed(
    pane: &mut ViewPane,
    id: NodeId,
    inst: &Inst,
    cx: &mut Context<ViewPane>,
) -> Option<WeakFocusHandle> {
    let ix = pane.dialogs.iter().position(|d| d.is(id, inst))?;
    let closed = pane.dialogs.remove(ix);
    pane.shut(closed.id, &closed.frame, cx);
    pane.fire(closed.id, "onClose", &closed.frame, Value::Null, cx);
    closed.back
}
