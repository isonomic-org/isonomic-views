// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Rule 5, tokens only: inside the renderer only `style.rs` reads the component library's
//! theme or names its icon set. Every other file draws with `style::Tokens` and asks `style`
//! for an icon, so a theme or icon rename in the library changes one file.

use std::path::{Path, PathBuf};

/// What reads the theme or names the icon set, as code writes it.
const NAMES: &[&str] = &[
    ".theme()",
    "ActiveTheme",
    "Theme::",
    "ThemeMode",
    "ThemeColor",
    "IconName",
];

/// The file allowed to name them.
const STYLE: &str = "style.rs";

/// The lines of one renderer source that read the theme or name the icon set, as
/// `line: name`. Comment lines are skipped.
pub fn scan_source(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let l = line.trim_start();
        if l.starts_with("//") {
            continue;
        }
        if let Some(name) = NAMES.iter().find(|n| names(l, n)) {
            found.push(format!("{}: {name}", i + 1));
        }
    }
    found
}

/// `name` appears in `line`, and when it starts with a letter, not as the end of a longer
/// identifier (`MyTheme::` is not `Theme::`).
fn names(line: &str, name: &str) -> bool {
    let ident = |c: char| c.is_alphanumeric() || c == '_';
    line.match_indices(name).any(|(at, _)| {
        !name.starts_with(ident) || !line[..at].chars().next_back().is_some_and(ident)
    })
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

/// Every place outside `style.rs` that reads the theme or names the icon set, as
/// `file:line: name`.
pub fn check(root: &Path) -> Vec<String> {
    let src = root.join("crates/views-gpui/src");
    let mut out = Vec::new();
    for file in renderer_files(root) {
        if allowed(&src, &file) {
            continue;
        }
        let text = std::fs::read_to_string(&file).unwrap_or_default();
        for found in scan_source(&text) {
            out.push(format!("{}:{found}", file.display()));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_name_is_found_on_its_line() {
        let text = "use ui::component::ActiveTheme;\n\
                    fn f(cx: &App) { let t = cx.theme(); }\n\
                    fn g() -> IconName { IconName::Close }\n\
                    fn h(cx: &mut App) { Theme::change(ThemeMode::Dark, None, cx); }\n";
        assert_eq!(
            scan_source(text),
            ["1: ActiveTheme", "2: .theme()", "3: IconName", "4: Theme::"]
        );
    }

    #[test]
    fn comments_and_longer_names_are_not_found() {
        let text = "// reads cx.theme() through style::tokens\n\
                    /// An IconName from style.\n\
                    fn f() { MyTheme::new(); let t = style::tokens(cx); }\n";
        assert!(scan_source(text).is_empty(), "{:?}", scan_source(text));
    }

    #[test]
    fn only_style_at_the_top_of_src_is_allowed() {
        let src = Path::new("/r/crates/views-gpui/src");
        assert!(allowed(src, &src.join("style.rs")));
        assert!(!allowed(src, &src.join("render.rs")));
        assert!(!allowed(src, &src.join("widgets/style.rs")));
    }

    #[test]
    fn the_renderer_reads_the_theme_only_in_style() {
        let root = crate::root();
        let files = renderer_files(&root);
        assert!(files.len() > 10, "found only {} files", files.len());
        let style = std::fs::read_to_string(root.join("crates/views-gpui/src/style.rs"))
            .unwrap_or_default();
        assert!(!scan_source(&style).is_empty(), "style.rs reads the theme");
        let bad = check(&root);
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }

    #[test]
    fn a_file_that_reads_the_theme_fails_the_check() {
        let dir = std::env::temp_dir().join(format!("xtask-theme-{}", std::process::id()));
        let src = dir.join("crates/views-gpui/src");
        std::fs::create_dir_all(src.join("widgets")).expect("make dirs");
        std::fs::write(src.join("style.rs"), "fn t(cx: &App) { cx.theme(); }\n").expect("write");
        std::fs::write(
            src.join("widgets/badge.rs"),
            "use ui::assets::IconName;\nfn ok() {}\n",
        )
        .expect("write");
        let bad = check(&dir);
        std::fs::remove_dir_all(&dir).ok();
        assert_eq!(bad.len(), 1, "{bad:?}");
        assert!(bad[0].ends_with("badge.rs:1: IconName"), "{bad:?}");
    }
}
