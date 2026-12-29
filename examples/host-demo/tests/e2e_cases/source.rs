// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Source that streams in or is edited while the reader works.

use crate::e2e_support::{Case, Demo};
use views_gpui::{Edit, Value};
use views_host_demo::VIEW;

/// The source streams in a few bytes at a time, as a model writes it: every prefix draws,
/// and the finished view works.
fn the_view_streams_in_and_works() {
    let mut d = Demo::open("the_view_streams_in_and_works");
    let pane = d.pane();
    d.cx.update(|cx| {
        pane.update(cx, |p, cx| {
            p.set_source("", cx);
        })
    });
    d.frames();
    let bytes = VIEW.as_bytes();
    let mut at = 0;
    while at < bytes.len() {
        let mut end = (at + 37).min(bytes.len());
        while !VIEW.is_char_boundary(end) {
            end += 1;
        }
        let chunk = &VIEW[at..end];
        d.cx.update(|cx| {
            pane.update(cx, |p, cx| {
                p.append(chunk, cx);
            })
        });
        d.frames();
        at = end;
    }
    d.step("streamed in");
    assert_eq!(d.open_orders(), 3);
    d.press_label("Approve", 0);
    assert_eq!(d.approved(), ["A-1001"]);
}

/// Edits to the source while the reader works keep the state; an edit that breaks the
/// markup draws something and an edit back restores the view.
fn edits_keep_state_and_survive_broken_markup() {
    let mut d = Demo::open("edits_keep_state_and_survive_broken_markup");
    d.press_label("Approve", 0);
    let pane = d.pane();
    let edit = |d: &mut Demo, find: &str, replace: &str| {
        let e = Edit::new(find, replace);
        let r =
            d.cx.update(|cx| pane.update(cx, |p, cx| p.apply_edits(&[e], cx)));
        assert!(r.is_ok(), "{find:?}: {r:?}");
        d.frames();
        d.step(&format!("edit {find:?}"));
    };
    edit(&mut d, "Open orders", "Waiting orders");
    edit(&mut d, "</Row>\n    </For>", "\n    </For>");
    edit(&mut d, "\n    </For>", "</Row>\n    </For>");
    assert_eq!(d.state("local.last"), Value::str("A-1001"));
    d.press_label("Approve", 0);
    assert_eq!(d.approved(), ["A-1001", "A-1002"]);
}

/// The status line counts the view's problems: a view with a bad expression says so.
fn the_status_line_counts_problems() {
    let mut d = Demo::open("the_status_line_counts_problems");
    let pane = d.pane();
    let r = d.cx.update(|cx| {
        pane.update(cx, |p, cx| {
            p.apply_edits(
                &[Edit::new("len(data.orders) == 0", "len(data.orders) ==")],
                cx,
            )
        })
    });
    assert!(r.is_ok());
    d.frames();
    d.step("broken expression");
    assert!(
        !d.diagnostics().is_empty(),
        "a broken expression is reported"
    );
}

/// Record incomplete code and nested lists before the rest of the document arrives.
fn text_blocks_stream_into_one_view() {
    let mut d = Demo::open("text_blocks_stream_into_one_view");
    let pane = d.pane();
    let source = include_str!("../../../../qa/e2e/text-blocks.view");
    d.cx.update(|cx| {
        pane.update(cx, |p, cx| {
            p.set_source("", cx);
        })
    });
    for chunk in source.split_inclusive('\n') {
        d.cx.update(|cx| {
            pane.update(cx, |p, cx| {
                p.append(chunk, cx);
            })
        });
        d.frames();
        d.step(chunk.trim_end());
    }
    d.cx.update(|cx| {
        let p = pane.read(cx);
        for (tag, expected) in [
            ("Code", "let x = 1;"),
            ("Item", "Mix"),
            ("Markdown", "<b>bold</b>"),
            ("Text", "Energy is E equals m c squared here."),
        ] {
            let shown = p.find(tag).and_then(|id| p.shown(id));
            assert!(
                shown.is_some_and(|s| s.contains(expected)),
                "{tag}: {shown:?}"
            );
        }
    });
}

pub const CASES: &[Case] = &[
    Case {
        name: "text_blocks_stream_into_one_view",
        run: text_blocks_stream_into_one_view,
        known: None,
    },
    Case {
        name: "the_view_streams_in_and_works",
        run: the_view_streams_in_and_works,
        known: None,
    },
    Case {
        name: "edits_keep_state_and_survive_broken_markup",
        run: edits_keep_state_and_survive_broken_markup,
        known: None,
    },
    Case {
        name: "the_status_line_counts_problems",
        run: the_status_line_counts_problems,
        known: None,
    },
];
