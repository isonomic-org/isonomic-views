// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Runs the cases of `tests/e2e.rs` on the main thread and reads the same arguments as
//! `cargo test`'s own runner, so `cargo test -- <args>` means what it usually does.

use std::{
    fs,
    panic::{self, AssertUnwindSafe},
    path::PathBuf,
    sync::Mutex,
};

use super::STEPS;

/// One case: its name, the test, and the issue that tracks it when it is known to fail.
#[derive(Clone, Copy)]
pub struct Case {
    pub name: &'static str,
    pub run: fn(),
    pub known: Option<&'static str>,
}

/// Which cases run without a known issue, which with one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Known {
    /// Cases with a known issue are skipped (the default).
    Skip,
    /// Only the cases with a known issue run (`--ignored`).
    Only,
    /// Every case runs (`--include-ignored`).
    Also,
}

/// What the arguments ask for.
#[derive(Debug, PartialEq, Eq)]
struct Args {
    filters: Vec<String>,
    skips: Vec<String>,
    exact: bool,
    known: Known,
    list: bool,
}

/// Flags of `cargo test`'s runner that take a value, as `--flag value` or `--flag=value`.
const WITH_VALUE: &[&str] = &[
    "--test-threads",
    "--format",
    "--color",
    "--logfile",
    "--skip",
    "--shuffle-seed",
    "-Z",
];

/// Flags of `cargo test`'s runner that take no value and change nothing here: the cases
/// run one at a time on the main thread, and their output is never captured.
const NO_VALUE: &[&str] = &[
    "--nocapture",
    "--no-capture",
    "--show-output",
    "--quiet",
    "-q",
    "--test",
    "--bench",
    "--report-time",
    "--ensure-time",
    "--shuffle",
    "--force-run-in-process",
    "--fail-fast",
];

impl Args {
    /// Read the arguments. A flag the runner does not know is an error, so that a value it
    /// would have taken is never read as a name filter that matches nothing.
    fn parse(args: &[String]) -> Result<Args, String> {
        let mut a = Args {
            filters: Vec::new(),
            skips: Vec::new(),
            exact: false,
            known: Known::Skip,
            list: false,
        };
        let mut it = args.iter();
        while let Some(arg) = it.next() {
            if !arg.starts_with('-') {
                a.filters.push(arg.clone());
                continue;
            }
            let (flag, inline) = match arg.split_once('=') {
                Some((f, v)) if f.starts_with("--") => (f, Some(v.to_string())),
                _ => (arg.as_str(), None),
            };
            if WITH_VALUE.contains(&flag) {
                let value = match inline {
                    Some(v) => v,
                    None => it.next().cloned().ok_or(format!("{flag} needs a value"))?,
                };
                if flag == "--skip" {
                    a.skips.push(value);
                }
                continue;
            }
            if inline.is_some() {
                return Err(format!("{flag} takes no value"));
            }
            match flag {
                "--exact" => a.exact = true,
                "--list" => a.list = true,
                "--ignored" => a.known = Known::Only,
                "--include-ignored" => a.known = Known::Also,
                f if NO_VALUE.contains(&f) => {}
                f => return Err(format!("unknown flag {f}")),
            }
        }
        Ok(a)
    }

    fn matches(&self, pattern: &str, name: &str) -> bool {
        if self.exact {
            name == pattern
        } else {
            name.contains(pattern)
        }
    }

    /// Whether a case is chosen by its name; `--skip` wins over a filter.
    fn chosen(&self, name: &str) -> bool {
        (self.filters.is_empty() || self.filters.iter().any(|f| self.matches(f, name)))
            && !self.skips.iter().any(|s| self.matches(s, name))
    }
}

static LAST_PANIC: Mutex<String> = Mutex::new(String::new());

fn exit_on_bad_args(args: &[String]) -> Args {
    match Args::parse(args) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("e2e: {e}");
            std::process::exit(2);
        }
    }
}

/// Run the chosen cases on this thread, one line per case. A case with a known issue is
/// skipped by default; `--ignored` runs only those, `--include-ignored` runs every case.
/// A known case's result is reported but does not fail the run. With `HOST_DEMO_E2E_OUT`
/// the results also go to `<dir>/results.tsv`.
pub fn run(cases: &[Case]) {
    check_args();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args = exit_on_bad_args(&args);
    let chosen: Vec<&Case> = cases.iter().filter(|c| args.chosen(c.name)).collect();
    if args.list {
        let shown = chosen.iter().filter(|c| match args.known {
            Known::Only => c.known.is_some(),
            _ => true,
        });
        for case in shown {
            println!("{}: test", case.name);
        }
        return;
    }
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
            format!("{}{at}", msg.replace(['\n', '\t'], " "));
    }));
    let out = std::env::var_os("HOST_DEMO_E2E_OUT").map(PathBuf::from);
    let mut rows = Vec::new();
    let (mut passed, mut failed, mut skipped, mut known_failed) = (0, 0, 0, 0);
    let mut filtered = cases.len() - chosen.len();
    let skip = |case: &Case| match args.known {
        Known::Skip => case.known.is_some(),
        Known::Only => case.known.is_none(),
        Known::Also => false,
    };
    if out.is_some() {
        let selected = chosen.iter().filter(|case| !skip(case)).count();
        println!("selected\t{selected}");
    }
    for case in chosen {
        let known = case.known.unwrap_or("");
        let skip = skip(case);
        if skip && case.known.is_none() {
            filtered += 1;
            continue;
        }
        if skip {
            skipped += 1;
            println!("case {} ... ignored ({known})", case.name);
            rows.push(format!("{}\tignored\t{known}\t", case.name));
            continue;
        }
        STEPS.with(|s| s.borrow_mut().clear());
        let result = panic::catch_unwind(AssertUnwindSafe(case.run));
        if out.is_some() {
            // Count attempts in memory, independently of the files saved by each step.
            let attempted = STEPS.with(|s| s.borrow().len());
            println!("attempted\t{}\t{attempted}", case.name);
        }
        match result {
            Ok(()) => {
                passed += 1;
                println!("case {} ... ok", case.name);
                rows.push(format!("{}\tok\t{known}\t", case.name));
            }
            Err(_) => {
                let msg = LAST_PANIC.lock().unwrap_or_else(|e| e.into_inner()).clone();
                let last = STEPS.with(|s| s.borrow().last().cloned().unwrap_or_default());
                if case.known.is_some() {
                    known_failed += 1;
                    println!("case {} ... FAILED as known ({known}): {msg}", case.name);
                    rows.push(format!(
                        "{}\tknown\t{known}\t{msg} (after step {last})",
                        case.name
                    ));
                } else {
                    failed += 1;
                    println!("case {} ... FAILED after step {last}: {msg}", case.name);
                    rows.push(format!(
                        "{}\tFAILED\t\t{msg} (after step {last})",
                        case.name
                    ));
                }
            }
        }
    }
    println!(
        "\ne2e: {passed} passed; {failed} failed; {known_failed} failed as known; \
         {skipped} ignored; {filtered} filtered out"
    );
    if let Some(dir) = out {
        let mut body = String::from("case\tresult\tissue\tnote\n");
        for row in rows {
            body.push_str(&row);
            body.push('\n');
        }
        let path = dir.join("results.tsv");
        if let Err(error) = fs::create_dir_all(&dir).and_then(|()| fs::write(&path, body)) {
            eprintln!("e2e: cannot write {}: {error}", path.display());
            std::process::exit(1);
        }
    }
    if failed > 0 {
        std::process::exit(1);
    }
}

/// Checks of the argument reader. [`run`] calls this first, so a reader that went wrong
/// fails every run instead of quietly choosing no case.
fn check_args() {
    let p = |s: &[&str]| Args::parse(&s.iter().map(|x| x.to_string()).collect::<Vec<_>>());
    let a = p(&["--test-threads", "1", "tab"]).expect("parse");
    assert_eq!(a.filters, ["tab"], "a flag's value is not a filter");
    let a = p(&["--test-threads=1", "--format", "pretty"]).expect("parse");
    assert!(a.filters.is_empty());
    let a = p(&["--skip", "wheel", "--exact", "tab"]).expect("parse");
    assert_eq!(
        (a.skips.as_slice(), a.exact),
        (&["wheel".to_string()][..], true)
    );
    assert!(a.chosen("tab") && !a.chosen("tabs") && !a.chosen("wheel"));
    assert_eq!(p(&["--ignored"]).expect("parse").known, Known::Only);
    assert_eq!(p(&["--include-ignored"]).expect("parse").known, Known::Also);
    assert_eq!(p(&[]).expect("parse").known, Known::Skip);
    assert!(p(&["--bogus"]).is_err(), "an unknown flag is refused");
    assert!(
        p(&["--test-threads"]).is_err(),
        "a missing value is refused"
    );
    assert!(p(&["--exact=yes"]).is_err());
    let a = p(&["a", "b", "--skip=b"]).expect("parse");
    assert!(a.chosen("xa") && !a.chosen("xb") && !a.chosen("c"));
}
