// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Every diagnostic code the engine reports, with what it means. The list is stable: a code
//! keeps its name and meaning, new codes are added, none is renamed.

/// Every diagnostic code the parser, the builder and its limits, the validator and the
/// runtime report, sorted by name, each with a one-line meaning. A code not in this list is a
/// bug; tests check every code the engine emits against it.
pub const CODES: &[(&str, &str)] = &[
    (
        "action",
        "an action failed when it ran (a bad path, a value of the wrong kind, a refusal)",
    ),
    (
        "bad-action",
        "an event prop holds something that is not a known action with the right arguments",
    ),
    (
        "bad-attribute",
        "a character in a tag that starts no attribute",
    ),
    (
        "bad-bind",
        "bind names something that is not writable local or shared state",
    ),
    ("bad-class", "a class word that is not an allowed utility"),
    (
        "bad-value",
        "a literal outside its prop's type, range or options; an icon, tone or palette word from an expression outside its set; or chart records that cannot be drawn",
    ),
    (
        "bare-text",
        "text directly inside a container; wrap it in <Text>",
    ),
    (
        "define-name",
        "a <Define> without a usable name, defined twice, or not directly inside <View>",
    ),
    (
        "define-param",
        "a template is used with an attribute that is not one of its parameters",
    ),
    (
        "define-recursive",
        "a template uses itself, directly or through another, so it is never expanded",
    ),
    (
        "duplicate-attribute",
        "an attribute set twice on one tag; the last one wins",
    ),
    (
        "duplicate-key",
        "rows of a For repeat a key, or two tabs or two written options share a value",
    ),
    (
        "else-without-if",
        "an <Else> that does not follow an <If> or an <Else when=...>",
    ),
    ("empty", "the view has no root element"),
    ("empty-expression", "an empty { } in text"),
    ("expr-eval", "an expression failed when it was evaluated"),
    ("expr-syntax", "an expression that does not parse"),
    (
        "extra-root",
        "an element after the root element; it is ignored",
    ),
    (
        "field-without-label",
        "a form field with no label; a screen reader names it only by its kind",
    ),
    (
        "gate-component",
        "a component that approves, permits or confirms for a person; no view may draw a gate",
    ),
    (
        "heading-skip",
        "a heading more than one level below the heading before it",
    ),
    (
        "host-denied",
        "the host refused or failed a request for data, an image, a slot or a call",
    ),
    (
        "icon-button-without-label",
        "a button that shows only an icon and has no name; give it a label, a word or a Tooltip",
    ),
    (
        "ignored-prop",
        "a prop or class word with no effect, as a child or another prop takes its place; it is ignored",
    ),
    ("invalid-child", "a child its parent does not accept"),
    (
        "limit",
        "more of something than the runtime allows, such as timers; the rest does not run",
    ),
    (
        "limit-depth",
        "nesting deeper than the depth limit is dropped",
    ),
    (
        "limit-file",
        "a file the host gave that a file input does not take: of another type, too large or one too many",
    ),
    (
        "limit-image",
        "an image too large or cut short to draw safely; a placeholder takes its place",
    ),
    (
        "limit-list",
        "a list longer than the list limit; only the first items are shown",
    ),
    (
        "limit-nodes",
        "more nodes than the node limit; the rest is dropped",
    ),
    (
        "limit-rate",
        "more notifications, questions or host requests in the rate window than a view may make; this one is skipped",
    ),
    (
        "limit-source",
        "a source longer than the source limit; the rest is ignored",
    ),
    (
        "limit-state",
        "a write that would take stored state past a size limit; nothing is stored",
    ),
    ("limit-text", "a text longer than the text limit is cut"),
    (
        "literal-required",
        "a prop that must be written as a literal was written as an expression",
    ),
    (
        "misplaced",
        "a component outside the parent it must be in, or inside one it may not be in",
    ),
    ("missing-prop", "a required prop is missing"),
    (
        "missing-version",
        "the root does not declare a catalog version",
    ),
    ("nested-view", "a <View> that is not the root"),
    (
        "outside-root",
        "text or an expression outside the root element; it is ignored",
    ),
    (
        "outside-tier",
        "a component the host's tier does not admit, such as an agent component outside a conversation",
    ),
    (
        "random-outside-action",
        "random(), randomInt() or shuffle() in a formula the view shows; they only work in an action",
    ),
    (
        "repaired",
        "a safe repair was made to the source before it was read; the message says which",
    ),
    ("root-not-view", "the root element is not <View>"),
    (
        "secret-in-shared",
        "a password field bound to shared state, which everyone sharing the view sees",
    ),
    (
        "shadowed-name",
        "a loop item, loop index or lambda parameter named like a scope or event; it hides that name there",
    ),
    ("stray-close", "a closing tag with no matching open tag"),
    ("stray-lt", "a '<' in text that starts no tag"),
    (
        "too-deep",
        "nesting deeper than the parser reads; the rest is ignored",
    ),
    ("unclosed-tag", "an element the source never closes"),
    (
        "unkeyed-list",
        "a loop over a worked-out list whose rows keep state has no key; a row's state stays at its place",
    ),
    ("unknown-component", "a tag that is not in the catalog"),
    (
        "unknown-function",
        "a call to a function that does not exist",
    ),
    (
        "unknown-markup",
        "markup the parser reads but this engine does not; it is ignored",
    ),
    (
        "unknown-name",
        "a name that is no scope or variable in reach",
    ),
    (
        "unknown-prop",
        "a prop the component does not have; it is ignored",
    ),
    (
        "unquoted-value",
        "an attribute value without quotes or braces",
    ),
    (
        "unsupported-version",
        "the view declares a catalog version this host does not support",
    ),
    (
        "url-not-allowed",
        "a URL or path where only a name the host resolves is allowed",
    ),
    (
        "view-action",
        "a fault in the actions a view declares; it declares none until it is fixed",
    ),
    (
        "watch-loop",
        "watchers kept changing each other's values; the last one to run was stopped",
    ),
    (
        "wrong-bracket",
        "an expression closed by the wrong bracket; it is ignored",
    ),
];

/// Whether `code` is in [`CODES`].
pub fn is_code(code: &str) -> bool {
    CODES.binary_search_by(|(c, _)| (*c).cmp(code)).is_ok()
}

/// The meaning of a code, if it is one.
pub fn code_meaning(code: &str) -> Option<&'static str> {
    CODES
        .binary_search_by(|(c, _)| (*c).cmp(code))
        .ok()
        .map(|i| CODES[i].1)
}
