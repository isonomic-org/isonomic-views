// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The tools' inputs, decoded strictly: a closed object, every string and list bounded.

use serde::Serialize;
use serde_json::{Map, Value};
use views_ir::Edit;

/// Most characters in a title.
pub const MAX_TITLE: usize = 120;
/// Most characters in an artifact id.
pub const MAX_ID: usize = 64;
/// Most edits in one `view_update`.
pub const MAX_EDITS: usize = 64;

/// What `view_create` takes.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct CreateInput {
    pub title: String,
    pub source: String,
}

/// What `view_update` takes.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct UpdateInput {
    pub id: String,
    pub edits: Vec<Edit>,
}

/// Why an input was refused: the field (a path such as `edits[2].find`) and what is wrong.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[non_exhaustive]
pub struct InputError {
    pub field: String,
    pub message: String,
}

impl InputError {
    pub(crate) fn new(field: impl Into<String>, message: impl Into<String>) -> InputError {
        InputError {
            field: field.into(),
            message: message.into(),
        }
    }
}

impl std::fmt::Display for InputError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.field.is_empty() {
            write!(f, "{}", self.message)
        } else {
            write!(f, "{}: {}", self.field, self.message)
        }
    }
}

impl std::error::Error for InputError {}

impl CreateInput {
    /// Decode a `view_create` input. `max_source` is the most bytes a source may have.
    pub fn decode(input: &Value, max_source: usize) -> Result<CreateInput, InputError> {
        let obj = object(input, "", &["title", "source"])?;
        let title = title(obj)?;
        let source = text(obj, "source", "source", max_source)?;
        Ok(CreateInput { title, source })
    }
}

impl UpdateInput {
    /// Decode a `view_update` input. `max_source` bounds each `find` and `replace`.
    pub fn decode(input: &Value, max_source: usize) -> Result<UpdateInput, InputError> {
        let obj = object(input, "", &["id", "edits"])?;
        let id = text(obj, "id", "id", MAX_ID)?;
        if id.chars().count() > MAX_ID {
            return Err(InputError::new(
                "id",
                format!("at most {MAX_ID} characters"),
            ));
        }
        let list = match obj.get("edits") {
            Some(Value::Array(list)) => list,
            Some(_) => return Err(InputError::new("edits", "must be a list")),
            None => return Err(InputError::new("edits", "is required")),
        };
        if list.is_empty() {
            return Err(InputError::new("edits", "needs at least one edit"));
        }
        if list.len() > MAX_EDITS {
            return Err(InputError::new(
                "edits",
                format!("at most {MAX_EDITS} edits in one update"),
            ));
        }
        let mut edits = Vec::with_capacity(list.len());
        for (i, item) in list.iter().enumerate() {
            let at = format!("edits[{i}]");
            let e = object(item, &at, &["find", "replace"])?;
            let find = text(e, "find", &format!("{at}.find"), max_source)?;
            let replace = match e.get("replace") {
                Some(Value::String(s)) if s.len() <= max_source => s.clone(),
                Some(Value::String(_)) => {
                    return Err(InputError::new(
                        format!("{at}.replace"),
                        format!("at most {max_source} bytes"),
                    ));
                }
                Some(_) => return Err(InputError::new(format!("{at}.replace"), "must be text")),
                None => return Err(InputError::new(format!("{at}.replace"), "is required")),
            };
            edits.push(Edit::new(find, replace));
        }
        Ok(UpdateInput { id, edits })
    }
}

/// A closed object: every key is one of `keys`.
fn object<'a>(v: &'a Value, at: &str, keys: &[&str]) -> Result<&'a Map<String, Value>, InputError> {
    let Value::Object(obj) = v else {
        return Err(InputError::new(at, "must be an object"));
    };
    if let Some(k) = obj.keys().find(|k| !keys.contains(&k.as_str())) {
        let field = if at.is_empty() {
            k.clone()
        } else {
            format!("{at}.{k}")
        };
        return Err(InputError::new(
            field,
            format!("is not a field; the fields are {}", keys.join(", ")),
        ));
    }
    Ok(obj)
}

/// A required, non-empty string of at most `max` bytes.
fn text(
    obj: &Map<String, Value>,
    key: &str,
    field: &str,
    max: usize,
) -> Result<String, InputError> {
    match obj.get(key) {
        Some(Value::String(s)) if s.is_empty() => Err(InputError::new(field, "must not be empty")),
        Some(Value::String(s)) if s.len() > max => {
            Err(InputError::new(field, format!("at most {max} bytes")))
        }
        Some(Value::String(s)) => Ok(s.clone()),
        Some(_) => Err(InputError::new(field, "must be text")),
        None => Err(InputError::new(field, "is required")),
    }
}

/// One line of 1 to [`MAX_TITLE`] characters, trimmed.
fn title(obj: &Map<String, Value>) -> Result<String, InputError> {
    let raw = text(obj, "title", "title", MAX_TITLE * 4)?;
    let t = raw.trim();
    if t.is_empty() {
        return Err(InputError::new("title", "must not be blank"));
    }
    if t.chars().count() > MAX_TITLE {
        return Err(InputError::new(
            "title",
            format!("at most {MAX_TITLE} characters"),
        ));
    }
    if t.chars().any(char::is_control) {
        return Err(InputError::new("title", "must be one line of plain text"));
    }
    Ok(t.to_string())
}
