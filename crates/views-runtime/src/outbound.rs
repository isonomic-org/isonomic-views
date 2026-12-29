// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! What a view hands out through the host when the reader presses something: text to the
//! clipboard (`copy`), a text file to save (`download`), the view to print (`print`) and a
//! message to the conversation (`ask`). Each asks the host, which denies by default, and runs
//! only from a press of the reader: never on load, from a timer, on a hover or a focus, or
//! after waiting for a late answer.

use views_expr::{Expr, Value};

use crate::{Effect, Frame, Runtime, ask::cut};

/// The event props that are a press of the reader. Only lists started through one of these
/// may hand something out. A hover, a focus, a key, a change of a value or a timer is not one.
pub const PRESSES: &[&str] = &[
    "onClick",
    "onSubmit",
    "onRowClick",
    "onAccept",
    "onAction",
    "onOpen",
];

/// The actions that hand something out through the host.
pub(crate) const OUTBOUND: [&str; 4] = ["copy", "download", "print", "ask"];

/// Most characters `copy` puts on the clipboard; a longer text is refused, not cut.
pub const MAX_COPY_CHARS: usize = 1_000_000;
/// Most characters of the text `download` saves; a longer text is refused, not cut.
pub const MAX_DOWNLOAD_CHARS: usize = 5_000_000;
/// Most characters of a file name `download` gives; a longer name is cut.
pub const MAX_FILE_NAME_CHARS: usize = 120;
/// Most characters of a message `ask` sends; a longer one is refused, not cut.
pub const MAX_MESSAGE_CHARS: usize = 4000;
/// Most characters of the context an `ask` attaches, written out as text.
pub const MAX_CONTEXT_CHARS: usize = 16_000;

/// A text file the view hands to the host to save. The host asks the reader where. Fields
/// may be added.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub struct Download<'a> {
    /// A plain file name, cleaned by [`file_name`]: never a path.
    pub name: &'a str,
    pub text: &'a str,
    /// The press that asked for it.
    pub act: Option<crate::Act<'a>>,
}

/// A message for the conversation, sent as the reader. The host may show it to the reader
/// for approval first, and should when its text was built from data. Fields may be added.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub struct Message<'a> {
    pub text: &'a str,
    /// State the view chose to attach for the model to see. Nothing else is attached.
    pub context: Option<&'a Value>,
    /// The press that sent it.
    pub act: Option<crate::Act<'a>>,
}

/// `name` made safe as a file name: the part after the last `/` or `\`, without control
/// characters or `: * ? " < > |`, without leading dots and spaces or trailing dots and
/// spaces, and at most [`MAX_FILE_NAME_CHARS`] characters. Empty becomes `download.txt`.
pub fn file_name(name: &str) -> String {
    let last = name.rsplit(['/', '\\']).next().unwrap_or("");
    let kept: String = last
        .chars()
        .filter(|c| !c.is_control() && !matches!(c, ':' | '*' | '?' | '"' | '<' | '>' | '|'))
        .collect();
    let kept = kept
        .trim_start_matches(['.', ' '])
        .trim_end_matches(['.', ' ']);
    let kept: String = kept.chars().take(MAX_FILE_NAME_CHARS).collect();
    let kept = kept.trim_end_matches(['.', ' ']);
    if kept.is_empty() {
        "download.txt".into()
    } else {
        kept.to_string()
    }
}

impl Runtime {
    /// The copy button of a code block in node `id` (a `Code`, or a code block in a
    /// `Markdown` body) was pressed: `text` is put on the clipboard through the host exactly as
    /// the action `copy(text)` in an `onClick` would, with the same effects and warnings, in
    /// the instance `frame` of the node that was pressed.
    pub fn copy_pressed(&self, id: views_ir::NodeId, frame: &Frame, text: &str) -> Vec<Effect> {
        let _by = self.started(false);
        let _act = self.acting(Some("onClick"));
        let call = Expr::Call("copy".into(), vec![Expr::Lit(Value::Str(text.into()))]);
        self.run_list(id, "onClick", frame, &Value::Null, &[call])
    }

    /// Whether the list now running was started by a press of the reader.
    pub(crate) fn pressed(&self) -> bool {
        self.act()
            .is_some_and(|(_, prop)| PRESSES.contains(&prop.as_str()))
    }

    /// Run `copy`, `download`, `print` or `ask`.
    pub(crate) fn outbound(
        &self,
        name: &str,
        args: &[Expr],
        frame: &Frame,
        event: &Value,
    ) -> Result<Effect, String> {
        let val = |i: usize| -> Result<Value, String> {
            args.get(i)
                .ok_or(format!("{name} needs argument {}", i + 1))
                .and_then(|e| self.run(e, frame, Some(event)))
        };
        let refused = |request: String, message: String| Effect::Host {
            request,
            ok: false,
            message: Some(message),
        };
        if !self.pressed() {
            return Ok(refused(
                name.to_string(),
                format!("{name} runs only when the reader presses something"),
            ));
        }
        let act = self.act();
        let act = act.as_ref().map(|(s, p)| crate::Act::new(*s, p));
        let done = |request: String, r: Result<(), crate::HostError>| match r {
            Ok(()) => Effect::Host {
                request,
                ok: true,
                message: None,
            },
            Err(e) => refused(request, e.to_string()),
        };
        match name {
            "copy" => {
                let text = val(0)?.to_text();
                if text.is_empty() {
                    return Err("there is nothing to copy".into());
                }
                if text.chars().count() > MAX_COPY_CHARS {
                    return Err(format!(
                        "the text is longer than {MAX_COPY_CHARS} characters"
                    ));
                }
                Ok(match self.host.copy(&text) {
                    Ok(()) => Effect::Copy { text },
                    Err(e) => refused("copy".into(), e.to_string()),
                })
            }
            "download" => {
                let name = file_name(&val(0)?.to_text());
                let text = val(1)?.to_text();
                if text.chars().count() > MAX_DOWNLOAD_CHARS {
                    return Err(format!(
                        "the text is longer than {MAX_DOWNLOAD_CHARS} characters"
                    ));
                }
                let file = Download {
                    name: &name,
                    text: &text,
                    act,
                };
                Ok(done(format!("download {name}"), self.host.download(&file)))
            }
            "print" => Ok(done("print".into(), self.host.print())),
            "ask" => {
                let text = val(0)?.to_text();
                let text = text.trim();
                if text.is_empty() {
                    return Err("there is nothing to send".into());
                }
                if text.chars().count() > MAX_MESSAGE_CHARS {
                    return Err(format!(
                        "the message is longer than {MAX_MESSAGE_CHARS} characters"
                    ));
                }
                let context = match args.get(1) {
                    Some(_) => Some(val(1)?),
                    None => None,
                };
                if let Some(c) = &context
                    && c.to_text().chars().count() > MAX_CONTEXT_CHARS
                {
                    return Err(format!(
                        "the context is longer than {MAX_CONTEXT_CHARS} characters"
                    ));
                }
                let msg = Message {
                    text,
                    context: context.as_ref(),
                    act,
                };
                Ok(done(
                    format!("ask {}", cut(text, 40)),
                    self.host.message(&msg),
                ))
            }
            other => Err(format!("unknown action '{other}'")),
        }
    }
}
