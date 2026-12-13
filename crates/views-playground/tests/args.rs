// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The playground's command line.

use std::path::PathBuf;

use views_playground::{Args, REPLAY_CHUNK, USAGE};

fn parse(args: &[&str]) -> Result<Args, String> {
    Args::parse(args.iter().copied())
}

#[test]
fn no_arguments_is_the_plain_playground() {
    let a = parse(&[]).unwrap_or_default();
    assert_eq!(a.file, None);
    assert!(!a.replay && !a.help);
    assert_eq!((a.speed, a.stop_at, a.press), (REPLAY_CHUNK, None, None));
}

#[test]
fn every_argument_reads_in_any_order() {
    let want = |a: Args| {
        assert_eq!(a.file, Some(PathBuf::from("corpus/todo-list.view")));
        assert!(a.replay);
        assert_eq!(
            (a.speed, a.stop_at, a.press),
            (3, Some(120), Some((40.0, 60.5)))
        );
    };
    let all = [
        "--file",
        "corpus/todo-list.view",
        "--replay",
        "--speed",
        "3",
        "--stop-at",
        "120",
        "--press",
        "40,60.5",
    ];
    want(parse(&all).unwrap_or_default());
    let shuffled = [
        "--press",
        "40, 60.5",
        "--stop-at",
        "120",
        "--speed",
        "3",
        "--replay",
        "--file",
        "corpus/todo-list.view",
    ];
    want(parse(&shuffled).unwrap_or_default());
}

#[test]
fn a_wrong_argument_is_an_error_that_names_it() {
    for (args, says) in [
        (&["--frob"][..], "unknown argument --frob"),
        (&["--file"][..], "--file needs a value"),
        (&["--speed", "0"][..], "--speed 0"),
        (&["--speed", "fast"][..], "--speed fast"),
        (&["--stop-at", "-1"][..], "--stop-at -1"),
        (&["--press", "10"][..], "--press 10"),
        (&["--press", "-1,4"][..], "--press -1,4"),
    ] {
        let e = parse(args).err().unwrap_or_default();
        assert!(e.contains(says), "{args:?}: {e}");
    }
}

#[test]
fn the_usage_has_a_line_for_every_argument() {
    for a in [
        "--file",
        "--replay",
        "--speed",
        "--stop-at",
        "--press",
        "--help",
    ] {
        assert_eq!(
            USAGE
                .lines()
                .filter(|l| l.trim_start().starts_with(a))
                .count(),
            1,
            "{a}"
        );
    }
    assert!(parse(&["--help"]).is_ok_and(|a| a.help));
}
