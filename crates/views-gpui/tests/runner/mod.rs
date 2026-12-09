// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! A runner for UI test files with `harness = false`: every case runs on the main thread, as
//! the UI platform needs on macOS, and each reports one line.

#![allow(dead_code)]

use std::{
    panic::{self, AssertUnwindSafe},
    sync::Mutex,
};

static LAST_PANIC: Mutex<String> = Mutex::new(String::new());

/// Run every case on this thread, one line per case, and exit non-zero if any failed. The
/// first non-flag argument filters cases by name, like the standard harness.
pub fn run(file: &str, cases: &[(&str, fn())]) {
    let filter = std::env::args().skip(1).find(|a| !a.starts_with('-'));
    panic::set_hook(Box::new(|info| {
        let msg = if let Some(s) = info.payload().downcast_ref::<&str>() {
            s.to_string()
        } else if let Some(s) = info.payload().downcast_ref::<String>() {
            s.clone()
        } else {
            "panic".to_string()
        };
        let at = info
            .location()
            .map(|l| format!(" ({}:{})", l.file(), l.line()))
            .unwrap_or_default();
        *LAST_PANIC.lock().unwrap_or_else(|e| e.into_inner()) =
            format!("{}{at}", msg.replace('\n', " "));
    }));
    let (mut ran, mut failed) = (0, 0);
    for (name, case) in cases {
        if filter.as_deref().is_some_and(|f| !name.contains(f)) {
            continue;
        }
        ran += 1;
        match panic::catch_unwind(AssertUnwindSafe(case)) {
            Ok(()) => println!("case {name} ... ok"),
            Err(_) => {
                failed += 1;
                let msg = LAST_PANIC.lock().unwrap_or_else(|e| e.into_inner()).clone();
                println!("case {name} ... FAILED: {msg}");
            }
        }
    }
    println!("\n{file}: {} passed; {failed} failed", ran - failed);
    if failed > 0 {
        std::process::exit(1);
    }
}
