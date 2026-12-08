// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The demo app end to end, as a reader uses it: the pointer, the keyboard and focus, the
//! wheel, window sizes, quick repeated input and a lot of data. Each case starts a new app.
//! The cases are in `e2e_cases/`, one file per area; `qa/e2e/run.sh` runs them with a
//! recording of every step.
//!
//! Like `smoke.rs`, this file has its own `main`: the UI platform must be created on the
//! main thread.

mod e2e_cases;
mod e2e_support;

fn main() {
    let cases: Vec<e2e_support::Case> = e2e_cases::AREAS.concat();
    e2e_support::run(&cases);
}
