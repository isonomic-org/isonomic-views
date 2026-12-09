// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Rule 5, tokens only: inside the renderer only `style.rs` reads the component library's
//! theme or names its icon set. Every other file draws with `style::Tokens` and asks `style`
//! for an icon, so a theme or icon rename in the library changes one file. The allow-list is
//! one file, `crates/views-gpui/src/style.rs`; the check reads every other source file under
//! `crates/views-gpui/src` (tests are not renderer code and are not read).
//!
//! What counts as reading the theme or naming icons, in code (comments and string literals
//! are left out first):
//! - an identifier with `Theme` in it (`Theme`, `ActiveTheme`, `ThemeMode`, `PlotTheme`), one
//!   that ends in `Tokens` other than the renderer's own `Tokens` (`ColorTokens`), one that
//!   ends in `Colors` (`StatusColors`), and `IconName`;
//! - a call to `.theme()` or a read of an app global (`global::<`, `try_global`,
//!   `global_mut`): the theme is one;
//! - `.path(` on a line whose string names `icons/`, an icon drawn by its file;
//! - `include!` and `#[path`, which would bring code from elsewhere past the check.
//!
//! `style.rs` may name all of these, but may not hand them on under another name: a public
//! `use` or `type` at any visibility (`pub`, `pub(crate)`, `pub(super)`, `pub(in …)`) that
//! names one is reported there, and so are `include!` and `#[path`.

use std::path::{Path, PathBuf};

/// Calls and attributes that read the theme or bring code past the check.
const CALLS: &[&str] = &[
    ".theme()",
    "global::<",
    "try_global",
    "global_mut",
    "include!",
    "#[path",
];

/// The file allowed to name them.
const STYLE: &str = "style.rs";

/// What an identifier says, if it names the theme or the icon set.
fn names_theme(ident: &str) -> bool {
    ident.contains("Theme")
        || (ident.ends_with("Tokens") && ident != "Tokens")
        || (ident.ends_with("Colors") && ident.len() > "Colors".len())
        || ident == "IconName"
}

/// The text with comments blanked out, and the text with comments and string and character
/// literals blanked out. Line breaks are kept, so line numbers still agree.
pub fn strip(text: &str) -> (String, String) {
    let c: Vec<char> = text.chars().collect();
    let (mut kept, mut code) = (String::new(), String::new());
    let blank = |ch: char| if ch == '\n' { '\n' } else { ' ' };
    let mut i = 0;
    while i < c.len() {
        let next = c.get(i + 1).copied();
        if c[i] == '/' && next == Some('/') {
            while i < c.len() && c[i] != '\n' {
                kept.push(' ');
                code.push(' ');
                i += 1;
            }
        } else if c[i] == '/' && next == Some('*') {
            let mut depth = 0;
            while i < c.len() {
                if c[i] == '/' && c.get(i + 1) == Some(&'*') {
                    depth += 1;
                } else if c[i] == '*' && c.get(i + 1) == Some(&'/') {
                    depth -= 1;
                    if depth == 0 {
                        kept.push_str("  ");
                        code.push_str("  ");
                        i += 2;
                        break;
                    }
                }
                kept.push(blank(c[i]));
                code.push(blank(c[i]));
                i += 1;
            }
        } else if c[i] == '"' || (c[i] == 'r' && matches!(next, Some('"') | Some('#'))) {
            // A string, or a raw string `r"…"` / `r#"…"#`.
            let start = i;
            let mut hashes = 0;
            let raw = c[i] == 'r';
            if raw {
                i += 1;
                while c.get(i) == Some(&'#') {
                    hashes += 1;
                    i += 1;
                }
                if c.get(i) != Some(&'"') {
                    // `r#ident`, not a string.
                    for &ch in &c[start..i] {
                        kept.push(ch);
                        code.push(ch);
                    }
                    continue;
                }
            }
            i += 1;
            while i < c.len() {
                if !raw && c[i] == '\\' {
                    i += 2;
                    continue;
                }
                if c[i] == '"' && (0..hashes).all(|k| c.get(i + 1 + k) == Some(&'#')) {
                    i += 1 + hashes;
                    break;
                }
                i += 1;
            }
            let end = i.min(c.len());
            for &ch in &c[start..end] {
                kept.push(ch);
                code.push(blank(ch));
            }
        } else if c[i] == '\'' {
            // A character literal (`'"'`, `'\n'`), or a lifetime, which is kept.
            let len = match (next, c.get(i + 2), c.get(i + 3)) {
                (Some('\\'), _, _) => (i + 2..c.len()).find(|&k| c[k] == '\'').map(|k| k + 1 - i),
                (Some(_), Some('\''), _) => Some(3),
                _ => None,
            };
            match len {
                Some(n) => {
                    for &ch in &c[i..(i + n).min(c.len())] {
                        kept.push(ch);
                        code.push(blank(ch));
                    }
                    i += n;
                }
                None => {
                    kept.push('\'');
                    code.push('\'');
                    i += 1;
                }
            }
        } else {
            kept.push(c[i]);
            code.push(c[i]);
            i += 1;
        }
    }
    (kept, code)
}

/// The identifiers of a line of code.
fn idents(line: &str) -> impl Iterator<Item = &str> {
    line.split(|c: char| !(c.is_alphanumeric() || c == '_'))
        .filter(|w| w.starts_with(|c: char| c.is_alphabetic() || c == '_'))
}

/// What one line of code (`code`, with comments and strings blanked; `kept`, with the
/// strings) reads of the theme or the icon set.
fn line_hits(kept: &str, code: &str) -> Vec<String> {
    let mut out: Vec<String> = idents(code)
        .filter(|w| names_theme(w))
        .map(str::to_string)
        .collect();
    out.extend(
        CALLS
            .iter()
            .filter(|c| code.contains(*c))
            .map(|c| c.to_string()),
    );
    if code.contains(".path(") && kept.contains("icons/") {
        out.push("an icon by its path".into());
    }
    let mut once = Vec::new();
    for hit in out {
        if !once.contains(&hit) {
            once.push(hit);
        }
    }
    once
}

/// The lines of one renderer source that read the theme or name the icon set, as
/// `line: what`.
pub fn scan_source(text: &str) -> Vec<String> {
    let (kept, code) = strip(text);
    let mut found = Vec::new();
    for (i, (k, c)) in kept.lines().zip(code.lines()).enumerate() {
        for hit in line_hits(k, c) {
            found.push(format!("{}: {hit}", i + 1));
        }
    }
    found
}

/// Whether a line of code starts a public `use` or `type` item, at any visibility
/// (`pub`, `pub(crate)`, `pub(super)`, `pub(in path)`), after any attributes on the line.
fn starts_public_item(code: &str) -> bool {
    let mut t = code.trim_start();
    while let Some(rest) = t.strip_prefix("#[") {
        let mut depth = 1;
        let end = rest.char_indices().find_map(|(i, ch)| {
            match ch {
                '[' => depth += 1,
                ']' => depth -= 1,
                _ => {}
            }
            (depth == 0).then_some(i)
        });
        match end {
            Some(i) => t = rest[i + 1..].trim_start(),
            None => return false,
        }
    }
    let Some(mut rest) = t.strip_prefix("pub") else {
        return false;
    };
    let rest_t = rest.trim_start();
    if let Some(inner) = rest_t.strip_prefix('(') {
        match inner.find(')') {
            Some(i) => rest = &inner[i + 1..],
            None => return false,
        }
    } else if rest.len() == rest_t.len() {
        // `pubx`, not `pub`.
        return false;
    }
    let rest = rest.trim_start();
    ["use ", "type "].iter().any(|k| rest.starts_with(k))
}

/// The lines of `style.rs` that break the rule there: a public `use` or `type` that hands the
/// theme or the icon set on under another name, and `include!` or `#[path`, which would bring
/// code past the check. As `line: what`.
pub fn scan_style(text: &str) -> Vec<String> {
    let (kept, code) = strip(text);
    let mut found = Vec::new();
    let mut public = false;
    for (i, (k, c)) in kept.lines().zip(code.lines()).enumerate() {
        if starts_public_item(c) {
            public = true;
        }
        for call in ["include!", "#[path"] {
            if c.contains(call) {
                found.push(format!("{}: {call}", i + 1));
            }
        }
        if public {
            for hit in line_hits(k, c) {
                if hit != "include!" && hit != "#[path" {
                    found.push(format!("{}: {hit} made public", i + 1));
                }
            }
        }
        if public && c.contains(';') {
            public = false;
        }
    }
    found
}

/// Whether a file of the renderer may read the theme: only `style.rs` at the top of `src`.
pub fn allowed(src: &Path, file: &Path) -> bool {
    file.strip_prefix(src).is_ok_and(|r| r == Path::new(STYLE))
}

/// Every source file of the renderer.
pub fn renderer_files(root: &Path) -> Vec<PathBuf> {
    let mut files = crate::walk(&root.join("crates/views-gpui/src"));
    files.sort();
    files
}

/// Every place that breaks the rule, as `file:line: what`.
pub fn check(root: &Path) -> Vec<String> {
    let src = root.join("crates/views-gpui/src");
    let mut out = Vec::new();
    for file in renderer_files(root) {
        let text = std::fs::read_to_string(&file).unwrap_or_default();
        let found = if allowed(&src, &file) {
            scan_style(&text)
        } else {
            scan_source(&text)
        };
        for f in found {
            out.push(format!("{}:{f}", file.display()));
        }
    }
    out
}

#[cfg(test)]
#[path = "theme_tests.rs"]
mod tests;
