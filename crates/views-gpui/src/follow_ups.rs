// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `FollowUps`: short next requests as chips, drawn with the library's prompt suggestions.
//! Pressing one runs `onSelect` with the text to send. Outside a conversation there is no one
//! to send it to, so the component is drawn as nothing.

use ui::{
    AnyElement, Context, ElementId, IntoElement, SharedString, Styled,
    extra::prompt_suggestions::{PromptSuggestions, Suggestion},
};
use views_expr::Value;
use views_ir::NodeId;
use views_runtime::Frame;

use crate::{ViewPane, agent::text};

/// The most chips shown: follow-ups are a handful, never a menu.
pub(crate) const MAX_FOLLOW_UPS: usize = 6;

/// The text a follow-up sends: its `prompt` when it has one, else its title.
pub(crate) fn to_send(item: &Value) -> String {
    let prompt = match item {
        Value::Map(_) => item.field("prompt").to_text(),
        _ => String::new(),
    };
    match prompt.trim().is_empty() {
        true => text(item, "title"),
        false => prompt,
    }
}

impl ViewPane {
    pub(crate) fn follow_ups(
        &mut self,
        id: NodeId,
        frame: &Frame,
        eid: ElementId,
        writing: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let items: Vec<Value> = self
            .agent_items(id, "items", frame)
            .into_iter()
            .filter(|it| !text(it, "title").trim().is_empty())
            .take(MAX_FOLLOW_UPS)
            .collect();
        let titles: Vec<String> = items.iter().map(|it| text(it, "title")).collect();
        self.note(id, frame, &titles.join("\n"));
        let chips = (items.iter().enumerate())
            .map(|(i, it)| Suggestion::new(i.to_string(), text(it, "title")).prompt(to_send(it)))
            .collect();
        let mut el = PromptSuggestions::new(eid, chips).chips();
        if let Some(t) = self.s(id, "title", frame) {
            el = el.heading(t);
        }
        // While its source still arrives, nothing in it can be pressed.
        if !writing {
            let pane = cx.entity().downgrade();
            let f = frame.clone();
            el = el.on_select(move |_, send: &SharedString, _, cx| {
                let send = Value::str(send.as_ref());
                let _ = pane.update(cx, |this, cx| this.fire(id, "onSelect", &f, send, cx));
            });
        }
        el.w_full().into_any_element()
    }
}
