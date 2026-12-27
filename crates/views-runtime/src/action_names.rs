// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The names of the actions, with their signature and what each does.

/// Names a view may use in an event handler, with their signature.
pub const ACTIONS: &[(&str, &str, &str)] = &[
    ("set", "set(path, value)", "Store a value."),
    ("toggle", "toggle(path)", "Flip a true/false value."),
    (
        "increment",
        "increment(path, by?)",
        "Add 1, or by, to a number; nothing stored counts as 0. A negative by counts down.",
    ),
    (
        "append",
        "append(path, item)",
        "Add an item to the end of a list.",
    ),
    (
        "insertAt",
        "insertAt(path, index, item)",
        "Put an item into a list before the given position; past the end adds it last.",
    ),
    (
        "remove",
        "remove(path, index | item => condition)",
        "Remove one item by position, or every item matching a condition.",
    ),
    (
        "reset",
        "reset(path?)",
        "Restore the starting value; with no path, all local state.",
    ),
    (
        "if",
        "if(cond, then, else?)",
        "Run the action, or [list of actions], in then when cond holds, else the ones in else. The rest of the list runs after it and sees what it stored.",
    ),
    (
        "query",
        "query(name, args?, into)",
        "Ask the host to run a named query and store the result. The actions after it wait for the answer; a failure drops them.",
    ),
    (
        "call",
        "call(name, args?, into?)",
        "Ask the host to run a named function, optionally storing the result. The actions after it wait for the answer; a failure drops them.",
    ),
    (
        "cancel",
        "cancel(name)",
        "Stop waiting for the query or call of that name; its answer is ignored and the actions after it do not run.",
    ),
    (
        "open",
        "open(target)",
        "Ask the host to open a document (doc:<id>), a record (<source>:<id>, as orders:42) or an http, https or mailto address.",
    ),
    (
        "notify",
        "notify(text, tone?)",
        "Show a short notification. Tones: info, success, warning, danger.",
    ),
    (
        "confirm",
        "confirm(text | {title, text, ok, cancel, tone})",
        "Ask the reader first; the actions after it run only if they agree.",
    ),
    (
        "focus",
        "focus(key)",
        "Move the focus to the element with this key. Only after the reader pressed something.",
    ),
    (
        "scrollTo",
        "scrollTo(key)",
        "Bring the element with this key into sight.",
    ),
    (
        "undo",
        "undo()",
        "Take back the reader's last change to local and saved state.",
    ),
    ("redo", "redo()", "Take again the change undo took back."),
    (
        "copy",
        "copy(text)",
        "Put text on the clipboard, if the host allows it. Only from a press.",
    ),
    (
        "download",
        "download(name, text)",
        "Hand a text file to the host to save; the reader chooses where. Only from a press.",
    ),
    (
        "print",
        "print()",
        "Ask the host to print the view. Only from a press.",
    ),
    (
        "ask",
        "ask(text, context?)",
        "Send a message to the conversation as the reader, with the state you attach for the model to see. The host may show it first. Only from a press.",
    ),
];
