// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Checks a view against the catalog. Diagnostics are machine-readable so a model can repair
//! its own output.

mod actions;
mod bind;
mod clamp;
pub(crate) mod content;
pub(crate) mod drawing;
pub use drawing::is_mark_color;
mod form;
mod inline;
mod items;
mod keys;
mod layout;
mod limits;
mod link_text;
mod loops;
mod menu;
mod names;
mod nav;
mod panes;
mod parts;
mod scope;
mod timer;

pub use clamp::{HEADING_LEVELS, MAX_LINES, heading_level, lines as clamp_lines};
pub use items::writes_items;
pub use menu::MAX_MENU_DEPTH;

use names::names_in;
use scope::scope_vars;
use views_ir::{Diagnostic, Doc, Kind, Node, Severity};

use crate::{
    Children, Component, Prop, Type, UNIVERSAL, VERSION, classes, closest, component, icons, tokens,
};

/// All diagnostics for a document, uncapped: parser and limit problems first, then catalog
/// checks.
pub(crate) fn all(doc: &Doc) -> Vec<Diagnostic> {
    let mut out = doc.diagnostics.clone();
    let Some(root) = doc.root_node() else {
        out.push(
            Diagnostic::new("empty", Severity::Error, "the view is empty")
                .hint("start with <View version=\"0.1\">"),
        );
        return out;
    };
    if !root.is("View") {
        out.push(
            Diagnostic::new(
                "root-not-view",
                Severity::Error,
                format!("the root is <{}>, not <View>", root.tag),
            )
            .on(root)
            .hint("wrap everything in <View version=\"0.1\">...</View>"),
        );
    } else {
        match root.prop("version") {
            None => out.push(
                Diagnostic::new(
                    "missing-version",
                    Severity::Warning,
                    "the view does not declare a catalog version",
                )
                .on(root)
                .hint(format!("add version=\"{VERSION}\" to <View>")),
            ),
            Some(v) if v != VERSION => out.push(
                Diagnostic::new(
                    "unsupported-version",
                    Severity::Error,
                    format!("catalog version {v} is not supported; this host supports {VERSION}"),
                )
                .on(root),
            ),
            _ => {}
        }
    }
    if root.is("View") && crate::view_actions::declares(root) {
        out.extend(crate::view_actions::check(root));
        out.push(crate::tier::outside_actions(root));
    }
    for id in doc.preorder() {
        let n = &doc.nodes[&id];
        if n.kind != Kind::Element {
            check_inline(doc, n, &mut out);
            continue;
        }
        if crate::is_gate(&n.tag) {
            out.push(crate::tier::gate_diagnostic(n));
            continue;
        }
        let Some(c) = component(&n.tag) else {
            let mut d = Diagnostic::new(
                "unknown-component",
                Severity::Error,
                format!("<{}> is not in the catalog", n.tag),
            )
            .on(n);
            let defined_later = (doc.nodes.values())
                .any(|o| o.is("Define") && o.prop("name") == Some(n.tag.as_str()));
            if defined_later {
                d = d.hint(format!(
                    "move <Define name=\"{}\"> above its first use",
                    n.tag
                ));
            } else if let Some(s) = closest(&n.tag, crate::COMPONENTS.iter().map(|c| c.tag)) {
                d = d.hint(format!("did you mean <{s}>?"));
            }
            out.push(d);
            continue;
        };
        if let Some(name) = n
            .prop("name")
            .filter(|t| c.tag == "Define" && component(t).is_some())
        {
            out.push(
                Diagnostic::new(
                    "define-name",
                    Severity::Error,
                    format!("a template may not be named like the component <{name}>"),
                )
                .on(n)
                .hint("give it a name of its own, such as Metric"),
            );
        }
        if crate::CONVERSATION.iter().any(|a| a.tag == c.tag) {
            out.push(crate::tier::outside_diagnostic(n));
        }
        if n.id != root.id && c.tag == "View" {
            out.push(
                Diagnostic::new(
                    "nested-view",
                    Severity::Error,
                    "<View> may only be the root",
                )
                .on(n),
            );
        }
        // Both kinds of items can be generated. Only menus admit intervening groups.
        let mut parent = n.parent.and_then(|p| doc.nodes.get(&p));
        while let Some(p) = parent.filter(|p| match c.parent {
            Some("Menu") => matches!(&*p.tag, "If" | "Else" | "For" | "MenuGroup"),
            Some("List") => matches!(&*p.tag, "If" | "Else" | "For"),
            _ => false,
        }) {
            parent = p.parent.and_then(|p| doc.nodes.get(&p));
        }
        let parent_tag = parent.map(|p| p.tag.as_str());
        // A context menu's items stand in it as they do in a menu.
        let in_context = c.parent == Some("Menu") && parent_tag == Some("ContextMenu");
        if let Some(want) = c.parent
            && parent_tag != Some(want)
            && !in_context
        {
            let mut d = Diagnostic::new(
                "misplaced",
                Severity::Error,
                format!("<{}> must be directly inside <{want}>", c.tag),
            )
            .on(n);
            if c.tag == "Column" {
                d = d.hint("for a vertical stack of content, use <Col>");
            }
            out.push(d);
        }
        if c.tag == "Else" && !after_branch(doc, n) {
            out.push(
                Diagnostic::new(
                    "else-without-if",
                    Severity::Error,
                    "<Else> must come right after an <If> or an <Else when=...>",
                )
                .on(n)
                .hint("put it directly after the If it belongs to, with nothing in between"),
            );
        }
        if c.tag == "Dialog"
            && let Some(outer) = ["Dialog", "Popover"]
                .into_iter()
                .find(|t| inside(doc, n, t))
        {
            let (msg, hint) = if outer == "Dialog" {
                (
                    "<Dialog> cannot be inside another <Dialog>",
                    "put the two side by side; the one opened later is shown on top",
                )
            } else {
                (
                    "<Dialog> cannot be inside a <Popover>",
                    "put the Dialog beside the Popover and open it from an action",
                )
            };
            out.push(
                Diagnostic::new("misplaced", Severity::Error, msg)
                    .on(n)
                    .hint(hint),
            );
        }
        if c.tag == "Popover" && inside(doc, n, "Popover") {
            out.push(
                Diagnostic::new(
                    "misplaced",
                    Severity::Error,
                    "<Popover> cannot be inside another <Popover>",
                )
                .on(n),
            );
        }
        inline::check(doc, n, &mut out);
        drawing::check(doc, n, &mut out);
        parts::check(doc, n, &mut out);
        panes::check(doc, n, &mut out);
        layout::check_grid(doc, n, &mut out);
        layout::check_ratio(n, &mut out);
        layout::check_tabs(doc, n, &mut out);
        items::check_options(n, &mut out);
        form::check(doc, n, &mut out);
        content::check(doc, n, false, &mut out);
        limits::check(n, &mut out);
        nav::check(doc, n, &mut out);
        scope::check_names(n, &mut out);
        if c.tag == "Timer" {
            timer::check(n, &mut out);
        }
        if c.tag == "Watch" {
            timer::check_watch(doc, n, &mut out);
        }
        if c.tag == "List" {
            items::check(doc, n, &mut out);
        }
        if c.tag == "For" {
            loops::check(doc, n, &mut out);
        }
        if c.prop("keys").is_some() {
            keys::check(n, &mut out);
        }
        // Only a text clamp has the 1 to 10 range; a skeleton's lines are drawn, not cut. A
        // heading's level is checked there too.
        if matches!(c.tag, "Text" | "Heading") {
            clamp::check(n, &mut out);
        }
        check_children(doc, n, menu::rule(doc, n).unwrap_or(c), &mut out);
        menu::check(doc, n, &mut out);
        let vars = scope_vars(doc, n);
        for prop in c.props.iter().filter(|p| p.required) {
            if !n.has(prop.name) {
                out.push(
                    Diagnostic::new(
                        "missing-prop",
                        Severity::Error,
                        format!("<{}> needs {}", c.tag, prop.name),
                    )
                    .on(n)
                    .hint(format!("{}: {}", prop.name, prop.doc)),
                );
            }
        }
        for (name, value) in n.props.iter() {
            match c.prop(name) {
                Some(p) => check_literal(n, p, value, &mut out),
                None => unknown_prop(n, c, name, &mut out),
            }
        }
        let mut key_vars = vars.clone();
        key_vars.extend(scope::own_vars(n));
        for (name, src) in n.bindings.iter() {
            match c.prop(name) {
                Some(p) => check_binding(
                    doc,
                    n,
                    p,
                    src,
                    if scope::sees_own(n, name) {
                        &key_vars
                    } else {
                        &vars
                    },
                    &mut out,
                ),
                None => unknown_prop(n, c, name, &mut out),
            }
        }
    }
    content::headings(doc, &mut out);
    out
}

fn check_inline(doc: &Doc, n: &Node, out: &mut Vec<Diagnostic>) {
    if n.kind == Kind::Expr {
        let vars = scope_vars(doc, n);
        check_expr(
            n,
            "text",
            n.binding("value").unwrap_or(""),
            &vars,
            false,
            out,
        );
    }
    let Some(parent) = n.parent.and_then(|p| doc.nodes.get(&p)) else {
        return;
    };
    if let Some(c) = component(&parent.tag)
        && matches!(c.children, Children::Any)
        && !matches!(
            c.tag,
            "If" | "Else" | "For" | "Tab" | "Section" | "Tooltip" | "Column" | "Item"
        )
        && !(c.tag == "Callout" && inline::all_inline(doc, parent))
    {
        out.push(
            Diagnostic::new(
                "bare-text",
                Severity::Warning,
                format!("text directly inside <{}>", c.tag),
            )
            .on(n)
            .hint("wrap it in <Text>"),
        );
    }
}

fn check_children(doc: &Doc, n: &Node, c: &Component, out: &mut Vec<Diagnostic>) {
    // A list written with `Item`s takes them through `If`, `Else` and `For`; what stands
    // beside them is reported with the items (`items.rs`).
    if c.tag == "List" && items::writes_items(doc, n) {
        return;
    }
    for k in n.children.iter().filter_map(|k| doc.nodes.get(k)) {
        // A part made for this component, such as a `List`'s `Item`, is always its child.
        let part =
            k.kind == Kind::Element && component(&k.tag).is_some_and(|kc| kc.parent == Some(c.tag));
        let bad = match c.children {
            _ if part => None,
            Children::None => Some(format!("<{}> takes no children", c.tag)),
            Children::Text if k.kind == Kind::Element => Some(format!(
                "<{}> takes only text; <{}> is ignored",
                c.tag, k.tag
            )),
            Children::Inline if k.kind == Kind::Element && !inline::in_sentence(&k.tag) => {
                Some(format!(
                    "<{}> takes only text and inline tags; <{}> is ignored",
                    c.tag, k.tag
                ))
            }
            Children::Styled if k.kind == Kind::Element && !inline::is_style(&k.tag) => {
                Some(if k.is("Link") {
                    format!("<{}> takes no <Link>; its text is one label", c.tag)
                } else {
                    format!(
                        "<{}> takes only text and inline tags other than <Link>; <{}> is ignored",
                        c.tag, k.tag
                    )
                })
            }
            Children::Only(tags) if k.kind != Kind::Element || !tags.contains(&k.tag.as_str()) => {
                Some(format!(
                    "<{}> takes only {}",
                    c.tag,
                    tags.iter()
                        .map(|t| format!("<{t}>"))
                        .collect::<Vec<_>>()
                        .join(", ")
                ))
            }
            _ => None,
        };
        let bad = bad.or_else(|| {
            (k.tag == "Sticky" && Some(k.id) != layout::first_element(doc, n))
                .then(|| "<Sticky> must be the first child of its <ScrollArea>".to_string())
        });
        if let Some(msg) = bad {
            out.push(Diagnostic::new("invalid-child", Severity::Error, msg).on(k));
        }
    }
}

fn unknown_prop(n: &Node, c: &Component, name: &str, out: &mut Vec<Diagnostic>) {
    let names = c.props.iter().chain(UNIVERSAL.iter()).map(|p| p.name);
    let mut d = Diagnostic::new(
        "unknown-prop",
        Severity::Warning,
        format!("<{}> has no prop '{name}'; it is ignored", c.tag),
    )
    .on(n);
    if let Some(s) = closest(name, names) {
        d = d.hint(format!("did you mean '{s}'?"));
    }
    out.push(d);
}

fn check_literal(n: &Node, p: &Prop, v: &str, out: &mut Vec<Diagnostic>) {
    let bad = |out: &mut Vec<Diagnostic>, msg: String, hint: String| {
        out.push(
            Diagnostic::new("bad-value", Severity::Error, format!("{}: {msg}", p.name))
                .on(n)
                .hint(hint),
        );
    };
    match p.ty {
        Type::Number if limits::number(v).is_none() => bad(
            out,
            format!("'{v}' is not a number"),
            format!("write {}={{{v}}} or a number", p.name),
        ),
        Type::Bool if v != "true" && v != "false" => bad(
            out,
            format!("'{v}' is not true or false"),
            format!("write {} alone for true", p.name),
        ),
        Type::Enum(opts) if !opts.contains(&v) => bad(
            out,
            format!("'{v}' is not allowed"),
            format!("use one of: {}", opts.join(", ")),
        ),
        Type::Tone if !tokens::TONES.contains(&v) => bad(
            out,
            format!("'{v}' is not a tone"),
            format!("use one of: {}", tokens::TONES.join(", ")),
        ),
        Type::Color if !tokens::PALETTE.contains(&v) => bad(
            out,
            format!("'{v}' is not a palette color; raw colors are not allowed"),
            format!("use one of: {}", tokens::PALETTE.join(", ")),
        ),
        Type::Icon if !icons::is_icon(v) => bad(
            out,
            format!("'{v}' is not a known icon"),
            icons::icon_hint(v),
        ),
        Type::Date if views_expr::parse_date(v).is_none() => bad(
            out,
            format!("'{v}' is not a date"),
            "write YYYY-MM-DD".into(),
        ),
        Type::Text if n.tag == "Grid" && p.name == "tracks" && !layout::good_tracks(v) => bad(
            out,
            format!("'{v}' is not a list of shares"),
            format!(
                "write one word per column, 1 to 6 of them, from: {}",
                crate::components::TRACKS.join(", ")
            ),
        ),
        Type::Class => {
            let (_, words) = classes::parse_class(v);
            for w in words {
                out.push(Diagnostic::new("bad-class", Severity::Error, format!("'{w}' is not an allowed utility; arbitrary values are rejected")).on(n).hint("use token utilities such as gap-3 p-4 w-full text-muted (see Class utilities)"));
            }
        }
        Type::Asset if views_runtime::is_location(v) => {
            out.push(
                Diagnostic::new(
                    "url-not-allowed",
                    Severity::Error,
                    format!("{}: a view cannot name a URL or path", p.name),
                )
                .on(n)
                .hint("use a name the host provides, or leave it out"),
            );
        }
        Type::Action => bad(
            out,
            "expects actions in braces".into(),
            format!("{}={{set(local.x, 1)}}", p.name),
        ),
        Type::Bind(_) => bad(
            out,
            "expects a state path in braces".into(),
            format!("{}={{local.value}}", p.name),
        ),
        Type::List | Type::Record => bad(
            out,
            format!("expects a {} in braces", p.ty.describe()),
            format!("{}={{...}}", p.name),
        ),
        _ => {}
    }
}

fn check_binding(
    doc: &Doc,
    n: &Node,
    p: &Prop,
    src: &str,
    vars: &[String],
    out: &mut Vec<Diagnostic>,
) {
    if p.literal_only {
        out.push(
            Diagnostic::new(
                "literal-required",
                Severity::Error,
                format!("{} must be a literal, like {}=\"...\"", p.name, p.name),
            )
            .on(n),
        );
        return;
    }
    match p.ty {
        Type::Action => actions::check(n, p.name, src, vars, out),
        Type::Bind(_) => {
            if check_expr(n, p.name, src, vars, false, out) {
                bind::check(doc, n, p.name, src, out);
            }
        }
        _ => {
            check_expr(n, p.name, src, vars, false, out);
        }
    }
}

/// Parse an expression and check the names and functions it uses. True if it parsed.
fn check_expr(
    n: &Node,
    prop: &str,
    src: &str,
    vars: &[String],
    event: bool,
    out: &mut Vec<Diagnostic>,
) -> bool {
    match views_expr::parse(src) {
        Ok(e) => {
            names_in(n, prop, &e, vars, event, out);
            true
        }
        Err(e) => {
            out.push(
                Diagnostic::new(
                    "expr-syntax",
                    Severity::Error,
                    format!("{prop}: {}", e.message),
                )
                .on(n)
                .hint("expressions use JavaScript-like syntax inside { }"),
            );
            false
        }
    }
}

/// Whether some ancestor of `n` has this tag.
fn inside(doc: &Doc, n: &Node, tag: &str) -> bool {
    let mut at = n.parent;
    while let Some(p) = at.and_then(|id| doc.nodes.get(&id)) {
        if p.tag == tag {
            return true;
        }
        at = p.parent;
    }
    false
}

/// Whether the element before `n` among its siblings (text does not count) is an `If`, or an
/// `Else` with a `when`.
fn after_branch(doc: &Doc, n: &Node) -> bool {
    let Some(parent) = n.parent.and_then(|p| doc.nodes.get(&p)) else {
        return false;
    };
    let before = parent
        .children
        .iter()
        .take_while(|c| **c != n.id)
        .filter_map(|c| doc.nodes.get(c))
        .filter(|c| c.kind == Kind::Element)
        .last();
    before.is_some_and(|b| b.tag == "If" || (b.tag == "Else" && b.has("when")))
}
