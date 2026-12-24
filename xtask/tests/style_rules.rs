// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The styling rules as checks. Only `style.rs` reads the theme or names the
//! icon set, and no renderer file other than `style.rs` holds a raw colour, size or duration.
//! Reads the repository's own source and corpus; runs nothing.

use std::{
    fs,
    path::{Path, PathBuf},
};

/// The repository root: the parent of the xtask folder.
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_default()
}

/// Every `.rs` or `.view` file under `dir`, sorted.
fn files(dir: &Path, ext: &str) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let Ok(entries) = fs::read_dir(dir) else {
        return out;
    };
    for e in entries.flatten() {
        let p = e.path();
        if p.is_dir() {
            out.extend(files(&p, ext));
        } else if p.extension().is_some_and(|x| x == ext) {
            out.push(p);
        }
    }
    out.sort();
    out
}

fn rel(p: &Path) -> String {
    p.strip_prefix(root())
        .unwrap_or(p)
        .to_string_lossy()
        .replace('\\', "/")
}

/// The renderer's mapping: `crates/views-gpui/src` without `style.rs`, and without the
/// screenshot tools (`bin/`, `headless.rs`) and the sample host (`fixtures.rs`), which are
/// not drawn by a view.
fn renderer() -> Vec<PathBuf> {
    files(&root().join("crates/views-gpui/src"), "rs")
        .into_iter()
        .filter(|p| {
            let r = rel(p);
            !r.ends_with("/style.rs")
                && !r.contains("/src/bin/")
                && !r.ends_with("/headless.rs")
                && !r.ends_with("/fixtures.rs")
        })
        .collect()
}

/// Code lines of a file with their numbers, comment lines left out.
fn code(p: &Path) -> Vec<(usize, String)> {
    fs::read_to_string(p)
        .unwrap_or_default()
        .lines()
        .enumerate()
        .filter(|(_, l)| !l.trim_start().starts_with("//"))
        .map(|(i, l)| (i + 1, l.to_string()))
        .collect()
}

/// The places in `files` where any of `pats` appears, as `file:line: pattern`.
fn find(files: &[PathBuf], pats: &[&str]) -> Vec<String> {
    let mut out = Vec::new();
    for f in files {
        for (n, l) in code(f) {
            for p in pats {
                if l.contains(p) {
                    out.push(format!("{}:{n}: {p}", rel(f)));
                }
            }
        }
    }
    out
}

/// The number literal right after `call(` on a line, when the argument is only a number.
fn literal_after(line: &str, call: &str) -> Vec<f64> {
    let mut out = Vec::new();
    let mut rest = line;
    while let Some(i) = rest.find(call) {
        let after = &rest[i + call.len()..];
        let arg: String = after
            .chars()
            .take_while(|c| c.is_ascii_digit() || *c == '.' || *c == '_')
            .collect();
        if !arg.is_empty()
            && after[arg.len()..].starts_with(')')
            && let Ok(v) = arg.replace('_', "").parse::<f64>()
        {
            out.push(v);
        }
        rest = after;
    }
    out
}

/// Given every renderer file but `style.rs`, when each is searched for
/// a read of the theme (`.theme()`, `ActiveTheme`), then none holds one.
#[test]
fn only_style_reads_the_theme() {
    let all = files(&root().join("crates/views-gpui/src"), "rs");
    assert!(all.len() > 10, "found only {} files", all.len());
    let others: Vec<PathBuf> = all
        .into_iter()
        .filter(|p| !rel(p).ends_with("/style.rs"))
        .collect();
    let bad = find(&others, &[".theme()", "ActiveTheme"]);
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// Given every renderer file but `style.rs`, when each is searched for
/// the library's icon set (`IconName`), then none names it, and `style.rs` does.
#[test]
fn only_style_names_the_icon_set() {
    let src = root().join("crates/views-gpui/src");
    let all = files(&src, "rs");
    let (style, others): (Vec<PathBuf>, Vec<PathBuf>) =
        all.into_iter().partition(|p| rel(p).ends_with("/style.rs"));
    assert_eq!(style.len(), 1);
    assert!(!find(&style, &["IconName"]).is_empty());
    let bad = find(&others, &["IconName"]);
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// Given the renderer's mapping (every views-gpui source file but
/// `style.rs`, the screenshot tools and the sample host), when each code line is searched for
/// colour constructors and for pixel, rem and duration literals other than 0 and 1, then none
/// holds one.
#[test]
fn no_raw_value_outside_style() {
    let files = renderer();
    assert!(files.len() > 10, "found only {} files", files.len());
    let mut bad = find(&files, &["hsla(", "rgb(", "rgba(", "from_hex"]);
    for f in &files {
        for (n, l) in code(f) {
            for lit in ["Hsla {", "Rgba {"] {
                // A struct literal, not a function returning one.
                if l.contains(lit) && !l.contains(&format!("-> {lit}")) {
                    bad.push(format!("{}:{n}: {lit}", rel(f)));
                }
            }
        }
    }
    for f in &files {
        for (n, l) in code(f) {
            for call in ["px(", "rems(", "rem(", "from_millis(", "from_secs("] {
                for v in literal_after(&l, call) {
                    if v != 0.0 && v != 1.0 {
                        bad.push(format!("{}:{n}: {call}{v})", rel(f)));
                    }
                }
            }
        }
    }
    assert!(bad.is_empty(), "raw values:\n{}", bad.join("\n"));
}

/// Given every corpus view, when each is searched for a bracketed
/// class value or a hex colour in an attribute, then none holds one.
#[test]
fn no_corpus_view_holds_a_bracket_or_a_hex_colour() {
    let views = files(&root().join("corpus"), "view");
    assert!(views.len() > 50, "found only {} views", views.len());
    let mut bad = Vec::new();
    for f in &views {
        let text = fs::read_to_string(f).unwrap_or_default();
        for (i, l) in text.lines().enumerate() {
            let mut rest = l;
            while let Some(at) = rest.find("class=\"") {
                let after = &rest[at + 7..];
                let class = &after[..after.find('"').unwrap_or(after.len())];
                if class.contains('[') {
                    bad.push(format!("{}:{}: {class}", rel(f), i + 1));
                }
                rest = after;
            }
            for (at, _) in l.match_indices("\"#") {
                let hex: String = l[at + 2..]
                    .chars()
                    .take_while(|c| c.is_ascii_hexdigit())
                    .collect();
                if matches!(hex.len(), 3 | 6 | 8) && l[at + 2 + hex.len()..].starts_with('"') {
                    bad.push(format!("{}:{}: #{hex}", rel(f), i + 1));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
