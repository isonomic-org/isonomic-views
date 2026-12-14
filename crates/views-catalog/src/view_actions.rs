// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! What a view written in a conversation may send back: the `actions` of its `<View>`. Each
//! names an action, the sentence the reader's message reads, and the values it carries. A
//! host forwards a declared action and refuses any other; the declaration is checked here so
//! the model hears what is wrong with it.

use serde::Serialize;
use views_expr::{Empty, Value};
use views_ir::{Diagnostic, Doc, Node, Severity};

/// Most actions one view declares.
pub const MAX_ACTIONS: usize = 8;
/// Most values one action carries.
pub const MAX_ACTION_VALUES: usize = 8;
/// Most characters in an action's or a value's name.
pub const MAX_ACTION_NAME: usize = 32;
/// Most characters in an action's label.
pub const MAX_ACTION_LABEL: usize = 80;
/// The kinds of value an action may carry.
pub const ACTION_KINDS: &[&str] = &["text", "number", "boolean"];

/// One declared action. Fields may be added.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[non_exhaustive]
pub struct ViewAction {
    /// What `call(name, ...)` names; lower case letters, digits and `_`, starting with a letter.
    pub name: String,
    /// The sentence the reader's message reads, as if they had typed it.
    pub label: String,
    /// Each value's name and kind (one of [`ACTION_KINDS`]), in name order.
    pub values: Vec<(String, &'static str)>,
}

impl ViewAction {
    /// The kind of the value `field`, if the action carries it.
    pub fn kind(&self, field: &str) -> Option<&'static str> {
        self.values
            .iter()
            .find(|(n, _)| n == field)
            .map(|(_, k)| *k)
    }
}

/// The actions the document's `<View>` declares: none when it declares none. A declaration
/// with any fault declares nothing; [`crate::check_in`] says what the fault is.
pub fn view_actions(doc: &Doc) -> Vec<ViewAction> {
    doc.root_node()
        .filter(|r| r.is("View"))
        .and_then(|r| declared(r).ok())
        .unwrap_or_default()
}

/// The diagnostic for a fault in the declaration, if it has one.
pub(crate) fn check(root: &Node) -> Option<Diagnostic> {
    let message = declared(root).err()?;
    Some(
        Diagnostic::new("view-action", Severity::Error, message)
            .on(root)
            .hint(
                "write actions={[{name: \"book\", label: \"Book this flight\", values: {flight: \"text\"}}]}",
            ),
    )
}

/// Whether the root declares actions at all.
pub(crate) fn declares(root: &Node) -> bool {
    root.binding("actions").is_some() || root.prop("actions").is_some()
}

fn declared(root: &Node) -> Result<Vec<ViewAction>, String> {
    if root.prop("actions").is_some() {
        return Err("actions must be a list in braces, not text".into());
    }
    let Some(src) = root.binding("actions") else {
        return Ok(vec![]);
    };
    let expr = views_expr::parse(src).map_err(|e| format!("actions: {}", e.message))?;
    // Nothing but the written-out list: a name of state or data does not evaluate here.
    let value = views_expr::evaluate(&expr, &Empty, views_expr::Limits::default())
        .map_err(|_| "actions must be written out in full; they may not read state or data")?;
    let Some(list) = value.as_list() else {
        return Err("actions must be a list of records".into());
    };
    if list.len() > MAX_ACTIONS {
        return Err(format!("at most {MAX_ACTIONS} actions"));
    }
    let mut out: Vec<ViewAction> = Vec::with_capacity(list.len());
    for (i, item) in list.iter().enumerate() {
        let at = format!("actions[{i}]");
        let Value::Map(m) = item else {
            return Err(format!("{at} must be a record"));
        };
        if let Some(k) = m
            .keys()
            .find(|k| !matches!(k.as_str(), "name" | "label" | "values"))
        {
            return Err(format!(
                "{at}.{k} is not a field; the fields are name, label, values"
            ));
        }
        let name = item.field("name");
        let name = name.as_str().ok_or(format!("{at}.name must be text"))?;
        word(name).map_err(|e| format!("{at}.name {e}"))?;
        if crate::is_gate(name) {
            return Err(format!(
                "{at}.name speaks of consent; a view never approves or permits, the app asks"
            ));
        }
        if out.iter().any(|a| a.name == name) {
            return Err(format!("{at}.name repeats the action {name:?}"));
        }
        let label = item.field("label");
        let label = label.as_str().map(str::trim).unwrap_or_default();
        if label.is_empty() {
            return Err(format!("{at}.label must be a sentence of text"));
        }
        if label.chars().count() > MAX_ACTION_LABEL || label.chars().any(char::is_control) {
            return Err(format!(
                "{at}.label must be one line of at most {MAX_ACTION_LABEL} characters"
            ));
        }
        let values = match item.field("values") {
            Value::Null => vec![],
            Value::Map(v) => {
                if v.len() > MAX_ACTION_VALUES {
                    return Err(format!("{at}.values: at most {MAX_ACTION_VALUES}"));
                }
                let mut values = Vec::with_capacity(v.len());
                for (field, kind) in v.iter() {
                    word(field).map_err(|e| format!("{at}.values.{field}: the name {e}"))?;
                    let kind = ACTION_KINDS
                        .iter()
                        .find(|k| kind.as_str() == Some(**k))
                        .ok_or(format!(
                            "{at}.values.{field} must be one of {}",
                            ACTION_KINDS.join(", ")
                        ))?;
                    values.push((field.clone(), *kind));
                }
                values
            }
            _ => return Err(format!("{at}.values must be a record of kinds")),
        };
        out.push(ViewAction {
            name: name.to_string(),
            label: label.to_string(),
            values,
        });
    }
    Ok(out)
}

/// A name: a lower case letter, then lower case letters, digits and `_`.
fn word(name: &str) -> Result<(), String> {
    let mut chars = name.chars();
    let first = chars.next().is_some_and(|c| c.is_ascii_lowercase());
    let rest = chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
    if !first || !rest {
        return Err("must be lower case letters, digits and _, starting with a letter".into());
    }
    if name.len() > MAX_ACTION_NAME {
        return Err(format!("must be at most {MAX_ACTION_NAME} characters"));
    }
    Ok(())
}
