// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! A skeleton's line count is not a text clamp, and class numbers are plain tokens.

use views_catalog::{check, parse_class};

fn codes(src: &str) -> Vec<String> {
    check(src).diagnostics.into_iter().map(|d| d.code).collect()
}

#[test]
fn a_skeleton_may_have_more_lines_than_a_text_clamp() {
    for n in ["\"11\"", "\"12\"", "{12}"] {
        let src = format!(r#"<View version="0.1"><Skeleton lines={n} /></View>"#);
        let r = check(&src);
        assert!(r.diagnostics.is_empty(), "{src}: {:?}", r.diagnostics);
    }
}

#[test]
fn a_text_clamp_keeps_its_range() {
    for tag in ["Text", "Heading"] {
        let src = format!(r#"<View version="0.1"><{tag} lines="11">a</{tag}></View>"#);
        assert_eq!(codes(&src), ["bad-value"], "{src}");
    }
}

#[test]
fn a_class_number_is_a_plain_token() {
    for w in [
        "gap-+3",
        "p-03",
        "w-+8",
        "w-008",
        "grid-cols-+2",
        "col-span-01",
        "line-clamp-+1",
        "gap-00",
        "p-",
    ] {
        assert_eq!(parse_class(w).1, [w], "{w}");
        let src = format!(r#"<View version="0.1"><Col class="{w}"></Col></View>"#);
        assert_eq!(codes(&src), ["bad-class"], "{w}");
    }
    for w in [
        "gap-0",
        "p-3",
        "w-8",
        "grid-cols-2",
        "line-clamp-1",
        "gap-10",
    ] {
        assert!(parse_class(w).1.is_empty(), "{w}");
    }
}
