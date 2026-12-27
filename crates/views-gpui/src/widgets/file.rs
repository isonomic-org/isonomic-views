// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `FileInput`: a button that asks the host for files, and a drop target for files dragged
//! onto it. What was dropped goes to the host alone; the view gets what the host answers.

use ui::{
    AnyElement, Context, ExternalPaths, InteractiveElement, IntoElement, ParentElement, Styled,
    component::{Disableable, button::Button, label::Label, v_flex},
    div,
};
use views_expr::Value;
use views_ir::NodeId;
use views_runtime::Frame;

use crate::{ViewPane, style};

/// The names of the files a `FileInput` holds, as the reader reads them.
pub(crate) fn chosen_names(v: &Value) -> Vec<String> {
    let name = |f: &Value| f.field("name").to_text();
    match v {
        Value::List(l) => l.iter().map(name).filter(|n| !n.is_empty()).collect(),
        Value::Map(_) => Some(name(v))
            .filter(|n| !n.is_empty())
            .into_iter()
            .collect(),
        _ => vec![],
    }
}

impl ViewPane {
    pub(super) fn file_el(
        &mut self,
        id: NodeId,
        frame: &Frame,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let multiple = self.flag(id, "multiple", frame);
        let disabled = self.flag(id, "disabled", frame);
        let names = chosen_names(&self.rt.eval(id, "bind", frame));
        let label = self.name(id, frame).unwrap_or_else(|| {
            if multiple {
                "Choose files".into()
            } else {
                "Choose a file".into()
            }
        });
        let chosen = match names.len() {
            0 => "No file chosen".to_string(),
            1 => names[0].clone(),
            n => format!("{n} files: {}", names.join(", ")),
        };
        // The chosen file is said with the control, so a reader hears it.
        self.note(id, frame, &format!("{label}: {chosen}"));
        let t = style::tokens(cx);
        let f = frame.clone();
        let button = Button::new(self.eid(id, frame))
            .outline()
            .label(if multiple {
                "Choose files"
            } else {
                "Choose a file"
            })
            .accessibility_label(format!("{label}, {chosen}"))
            .disabled(disabled)
            .on_click(cx.listener(move |this, _, _, cx| this.pick(id, &f, &[], cx)));
        let button = button.icon(style::upload_icon());
        let f = frame.clone();
        let zone = div()
            .id(self.eid_as("drop", id, frame))
            .rounded(style::round())
            .border(style::ring())
            .border_color(t.background)
            .child(button);
        let zone = if disabled {
            zone
        } else {
            zone.drag_over::<ExternalPaths>(move |s, _, _, _| s.border_color(t.primary))
                .on_drop(cx.listener(move |this, paths: &ExternalPaths, _, cx| {
                    let dropped: Vec<String> = paths
                        .paths()
                        .iter()
                        .map(|p| p.to_string_lossy().into_owned())
                        .collect();
                    if !dropped.is_empty() {
                        this.pick(id, &f, &dropped, cx);
                    }
                }))
        };
        v_flex()
            .gap_1()
            .child(zone)
            .child(Label::new(chosen).text_sm().text_color(t.muted_foreground))
            .into_any_element()
    }

    /// Ask the host for files for the `FileInput` `id`, or hand it the files dropped there.
    fn pick(&mut self, id: NodeId, frame: &Frame, dropped: &[String], cx: &mut Context<Self>) {
        let effects = self.rt.pick_files(id, frame, dropped);
        self.took(effects, cx);
        cx.notify();
    }

    /// The host's later answer to a file pick (it answered `Reply::Later`): the files the
    /// reader chose, as a list of `{name, size, type, asset}`, or why not.
    pub fn files_chosen(
        &mut self,
        ticket: u64,
        answer: Result<Value, views_runtime::HostError>,
        cx: &mut Context<Self>,
    ) {
        let effects = self.rt.files_chosen(ticket, answer);
        self.took(effects, cx);
        cx.notify();
    }
}
