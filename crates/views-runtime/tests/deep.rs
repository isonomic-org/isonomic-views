// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! A formula too tall to evaluate is a diagnostic, not a crash.

use std::rc::Rc;

use views_ir::{Doc, Limits};
use views_runtime::{DenyAll, Frame, MemoryStore, Runtime, Value};

#[test]
fn a_long_chain_in_a_view_is_a_diagnostic() {
    let sum = vec!["1"; 8_000].join("+");
    let path = format!("shared{}", ".a".repeat(8_000));
    let src = format!(
        "<View version=\"0.1\"><Text>{{{sum}}}</Text><Text>{{{path}}}</Text><Text>{{1+2}}</Text></View>"
    );
    // A spawned thread's stack, smaller than the main thread's.
    std::thread::Builder::new()
        .stack_size(2 << 20)
        .spawn(move || {
            let rt = Runtime::new(
                Doc::parse(&src, &Limits::default()),
                Rc::new(DenyAll),
                MemoryStore::handle(),
                Limits::default(),
            );
            let texts: Vec<_> = rt
                .doc()
                .preorder()
                .into_iter()
                .filter(|id| rt.doc().nodes[id].tag == "Text")
                .collect();
            let shown: Vec<String> = texts
                .iter()
                .map(|id| rt.text(*id, &Frame::root()))
                .collect();
            assert_eq!(shown.last().map(String::as_str), Some("3"), "{shown:?}");
            let deep = rt
                .diagnostics()
                .into_iter()
                .filter(|d| d.message.contains("too deeply"))
                .count();
            assert_eq!(deep, 2, "{:?}", rt.diagnostics());
        })
        .expect("thread")
        .join()
        .expect("no panic");
}
