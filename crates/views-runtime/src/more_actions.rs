// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The actions that move the focus, scroll, and undo and redo the reader's steps.

use views_expr::{Expr, Value};

use crate::{Effect, Frame, Runtime};

impl Runtime {
    /// Run the action `name`, or say it is no action.
    pub(crate) fn more_action(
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
        match name {
            "focus" => self.aim(&val(0)?, true),
            "scrollTo" => self.aim(&val(0)?, false),
            "undo" | "redo" => {
                let back = name == "undo";
                let out = if back { self.undo() } else { self.redo() };
                Ok(Effect::Undone {
                    back,
                    scopes: (out.into_iter())
                        .filter_map(|e| match e {
                            Effect::Set { path, .. } => Some(path),
                            _ => None,
                        })
                        .collect(),
                })
            }
            other => Err(format!("unknown action '{other}'")),
        }
    }
}
