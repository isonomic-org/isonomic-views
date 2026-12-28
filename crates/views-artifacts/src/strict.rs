// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! A tool's input as whole JSON, read strictly: an object that names a key twice is refused,
//! so what a live preview read (the first value) can never differ from what is run (with a
//! lenient reader, the last).

use std::cell::RefCell;
use std::fmt;

use serde::de::{self, DeserializeSeed, Deserializer, MapAccess, SeqAccess, Visitor};
use serde_json::{Map, Number, Value};

/// Why the text is not a tool input.
#[derive(Debug)]
pub(crate) enum Refused {
    /// A key named twice, at this path (`source`, `edits[1].find`).
    Duplicate(String),
    /// Not whole JSON.
    Syntax(serde_json::Error),
}

/// Read `text` as one JSON value. Nesting is bounded by serde_json's own depth limit.
pub(crate) fn parse(text: &str) -> Result<Value, Refused> {
    let twice = RefCell::new(None);
    let mut de = serde_json::Deserializer::from_str(text);
    let read = Seed {
        path: "",
        twice: &twice,
    }
    .deserialize(&mut de)
    .and_then(|v| de.end().map(|()| v));
    match (read, twice.into_inner()) {
        (_, Some(path)) => Err(Refused::Duplicate(path)),
        (Ok(v), None) => Ok(v),
        (Err(e), None) => Err(Refused::Syntax(e)),
    }
}

/// One value at `path`; the first key named twice is written to `twice`.
#[derive(Clone, Copy)]
struct Seed<'a, 'p> {
    path: &'p str,
    twice: &'a RefCell<Option<String>>,
}

impl<'de> DeserializeSeed<'de> for Seed<'_, '_> {
    type Value = Value;

    fn deserialize<D: Deserializer<'de>>(self, d: D) -> Result<Value, D::Error> {
        d.deserialize_any(self)
    }
}

impl<'de> Visitor<'de> for Seed<'_, '_> {
    type Value = Value;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a JSON value")
    }

    fn visit_bool<E>(self, v: bool) -> Result<Value, E> {
        Ok(Value::Bool(v))
    }

    fn visit_i64<E>(self, v: i64) -> Result<Value, E> {
        Ok(Value::Number(v.into()))
    }

    fn visit_u64<E>(self, v: u64) -> Result<Value, E> {
        Ok(Value::Number(v.into()))
    }

    fn visit_f64<E>(self, v: f64) -> Result<Value, E> {
        Ok(Number::from_f64(v).map_or(Value::Null, Value::Number))
    }

    fn visit_str<E>(self, v: &str) -> Result<Value, E> {
        Ok(Value::String(v.to_string()))
    }

    fn visit_string<E>(self, v: String) -> Result<Value, E> {
        Ok(Value::String(v))
    }

    fn visit_unit<E>(self) -> Result<Value, E> {
        Ok(Value::Null)
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Value, A::Error> {
        let mut items = Vec::new();
        loop {
            let path = format!("{}[{}]", self.path, items.len());
            let seed = Seed {
                path: &path,
                twice: self.twice,
            };
            match seq.next_element_seed(seed)? {
                Some(v) => items.push(v),
                None => return Ok(Value::Array(items)),
            }
        }
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Value, A::Error> {
        let mut obj = Map::new();
        while let Some(key) = map.next_key::<String>()? {
            let path = match self.path {
                "" => key.clone(),
                p => format!("{p}.{key}"),
            };
            if obj.contains_key(&key) {
                *self.twice.borrow_mut() = Some(path);
                return Err(de::Error::custom("a key named twice"));
            }
            let seed = Seed {
                path: &path,
                twice: self.twice,
            };
            let v = map.next_value_seed(seed)?;
            obj.insert(key, v);
        }
        Ok(Value::Object(obj))
    }
}
