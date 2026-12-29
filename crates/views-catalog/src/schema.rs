// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! JSON Schema for the tree form of a view, generated from the catalog.
//!
//! The tree form is the node map written as nested JSON: `{"type": "Slider", "props": {...},
//! "children": [...]}`. A literal prop is a JSON string; an expression is `{"$expr": "..."}`;
//! text children are strings. Adapters for other view formats map to and from this shape.

use serde_json::{Map, Value, json};

use crate::{COMPONENTS, Children, Type, UNIVERSAL, VERSION, icons, tokens};

pub fn json_schema() -> Value {
    let mut defs = Map::new();
    defs.insert("expr".into(), json!({
        "type": "object", "required": ["$expr"], "additionalProperties": false,
        "properties": {"$expr": {"type": "string", "description": "Expression source, as written between braces."}}
    }));
    defs.insert("text".into(), json!({"type": "string"}));
    // One shared list: the icon set is large, and several props take an icon.
    defs.insert("icon".into(), json!({"enum": icons::icons()}));
    // So are the tones and the palette, which many props take.
    defs.insert("tone".into(), json!({"enum": tokens::TONES}));
    defs.insert("color".into(), json!({"enum": tokens::PALETTE}));
    // The props every element accepts are written once and referred to from each component.
    for p in UNIVERSAL {
        defs.insert(p.name.into(), prop_schema(p.ty, p.literal_only, p.doc));
    }
    let mut any_node = Vec::new();
    for c in COMPONENTS {
        let mut props = Map::new();
        let mut required = Vec::new();
        // A component's own prop wins over a universal one of the same name (`Table`'s
        // `key` names rows), as `Component::prop` finds it.
        for p in c.props.iter().chain(UNIVERSAL.iter()) {
            if props.contains_key(p.name) {
                continue;
            }
            if UNIVERSAL.iter().any(|u| std::ptr::eq(u, p)) {
                props.insert(
                    p.name.into(),
                    json!({"$ref": format!("#/$defs/{}", p.name)}),
                );
                continue;
            }
            let mut s = prop_schema(p.ty, p.literal_only, p.doc);
            if (c.tag, p.name) == ("Heading", "level") {
                levels(&mut s);
            }
            props.insert(p.name.into(), s);
            if p.required {
                required.push(p.name);
            }
        }
        let children = match c.children {
            Children::None => json!({"type": "array", "maxItems": 0}),
            Children::Text => {
                json!({"type": "array", "items": {"anyOf": [{"$ref": "#/$defs/text"}, {"$ref": "#/$defs/expr"}]}})
            }
            Children::Inline => json!({"type": "array", "items": {"$ref": "#/$defs/inline"}}),
            Children::Styled => json!({"type": "array", "items": {"$ref": "#/$defs/styled"}}),
            // A menu's items may stand inside `If`, `Else` and `For` in the menu, so their
            // children also allow a `MenuItem` (and a `ContextMenu`'s, its items); the validator
            // checks that a menu is around it.
            Children::Any if matches!(c.tag, "If" | "Else" | "For" | "ContextMenu") => {
                json!({"type": "array", "items": {"$ref": "#/$defs/branch"}})
            }
            Children::Any => json!({"type": "array", "items": {"$ref": "#/$defs/child"}}),
            Children::Only(tags) => {
                json!({"type": "array", "items": {"anyOf": tags.iter().map(|t| json!({"$ref": format!("#/$defs/{t}")})).collect::<Vec<_>>()}})
            }
        };
        defs.insert(c.tag.into(), json!({
            "type": "object",
            "description": c.doc,
            "x-category": c.category.name(),
            "x-role": c.role,
            "required": ["type"],
            "additionalProperties": false,
            "properties": {
                "type": {"const": c.tag},
                "props": {"type": "object", "properties": props, "required": required, "additionalProperties": false},
                "children": children,
            }
        }));
        if c.tag != "View" && c.parent.is_none() {
            any_node.push(json!({"$ref": format!("#/$defs/{}", c.tag)}));
        }
    }
    any_node.push(json!({"$ref": "#/$defs/text"}));
    any_node.push(json!({"$ref": "#/$defs/expr"}));
    let mut branch = any_node.clone();
    branch.insert(0, json!({"$ref": "#/$defs/MenuItem"}));
    branch.insert(1, json!({"$ref": "#/$defs/MenuRadio"}));
    branch.insert(2, json!({"$ref": "#/$defs/MenuGroup"}));
    defs.insert("child".into(), json!({"anyOf": any_node}));
    defs.insert("branch".into(), json!({"anyOf": branch}));
    let mut inline: Vec<Value> = (crate::INLINE_TAGS.iter())
        .chain(crate::INLINE_ATOMS)
        .map(|t| json!({"$ref": format!("#/$defs/{t}")}))
        .collect();
    inline.push(json!({"$ref": "#/$defs/text"}));
    inline.push(json!({"$ref": "#/$defs/expr"}));
    defs.insert("inline".into(), json!({"anyOf": inline}));
    let mut styled: Vec<Value> = crate::STYLE_TAGS
        .iter()
        .map(|t| json!({"$ref": format!("#/$defs/{t}")}))
        .collect();
    styled.push(json!({"$ref": "#/$defs/text"}));
    styled.push(json!({"$ref": "#/$defs/expr"}));
    defs.insert("styled".into(), json!({"anyOf": styled}));
    json!({
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "$id": format!("isonomic:views/catalog/{VERSION}"),
        "title": format!("Isonomic View (catalog {VERSION})"),
        "description": "A view in tree form. Generated from the catalog; do not edit by hand.",
        "$ref": "#/$defs/View",
        "$defs": defs,
    })
}

/// A heading's `level`, written as a literal, is one of its four levels.
fn levels(s: &mut Value) {
    let (lo, hi) = (crate::HEADING_LEVELS.start(), crate::HEADING_LEVELS.end());
    if let Some(lit) = s.get_mut("anyOf").and_then(|a| a.get_mut(0)) {
        *lit = json!({"type": "integer", "minimum": lo, "maximum": hi});
    }
}

fn prop_schema(ty: Type, literal_only: bool, doc: &str) -> Value {
    let lit = match ty {
        Type::Text | Type::Asset | Type::Class => json!({"type": "string"}),
        Type::Number => json!({"type": "number"}),
        Type::Bool => json!({"type": "boolean"}),
        Type::Enum(v) => json!({"enum": v}),
        Type::Tone => json!({"$ref": "#/$defs/tone"}),
        Type::Color => json!({"$ref": "#/$defs/color"}),
        Type::Icon => json!({"$ref": "#/$defs/icon"}),
        Type::Date => json!({"type": "string", "pattern": "^\\d{4}-\\d{2}-\\d{2}$"}),
        Type::List | Type::Record | Type::Any | Type::Bind(_) | Type::Action => Value::Null,
    };
    let expr = json!({"$ref": "#/$defs/expr"});
    let mut s = match (lit.is_null(), literal_only) {
        (true, _) => expr,
        (false, true) => lit,
        (false, false) => json!({"anyOf": [lit, expr]}),
    };
    if let Value::Object(m) = &mut s {
        m.insert("description".into(), json!(doc));
        m.insert("x-type".into(), json!(ty.describe()));
    }
    s
}
