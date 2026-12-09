// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Rule 8, hermetic tests: no test reaches the network, reads the real clock or waits for
//! real time. Tests move time with the fixture host's clock (`with_time`, `advance`). Files
//! under `tests/` are scanned whole; other files only inside their `#[cfg(test)]` items.

use std::path::{Path, PathBuf};

/// What a test may not name. Each is split so that this file does not name it whole.
fn forbidden() -> Vec<String> {
    [
        ["Instant", "::now"],
        ["System", "Time"],
        ["thread", "::sleep"],
        ["std", "::net"],
        ["Tcp", "Stream"],
        ["Udp", "Socket"],
    ]
    .iter()
    .map(|p| p.concat())
    .collect()
}

/// Names that read the clock or sleep once imported, as in `use std::time::{Instant, …}`.
fn imported() -> Vec<String> {
    [["Ins", "tant"], ["sle", "ep"]]
        .iter()
        .map(|p| p.concat())
        .collect()
}

/// The lines of one test file that break rule 8, as `line: pattern`. Comments are skipped.
pub fn scan_tests(text: &str) -> Vec<String> {
    let forbidden = forbidden();
    let imported = imported();
    let mut found = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let l = line.trim_start();
        if l.starts_with("//") {
            continue;
        }
        let hit = forbidden
            .iter()
            .find(|p| l.contains(p.as_str()))
            .or_else(|| {
                l.starts_with("use ")
                    .then(|| imported.iter().find(|p| has_word(l, p)))
                    .flatten()
            });
        if let Some(p) = hit {
            found.push(format!("{}: {p}", i + 1));
        }
    }
    found
}

/// `word` appears in `line` with no letter, digit or `_` on either side.
fn has_word(line: &str, word: &str) -> bool {
    let ident = |c: char| c.is_alphanumeric() || c == '_';
    line.match_indices(word).any(|(at, _)| {
        let before = line[..at].chars().next_back();
        let after = line[at + word.len()..].chars().next();
        !before.is_some_and(ident) && !after.is_some_and(ident)
    })
}

/// The lines of `text` inside items marked `#[cfg(test)]`, every other line left blank so
/// that line numbers stay those of the file. An item ends at its first `;` or at the `}` that
/// closes its first `{`; braces inside strings and comments are not told apart.
pub fn test_items(text: &str) -> String {
    let marker = ["#[cfg(", "test)]"].concat();
    let mut out = Vec::new();
    let mut inside = false;
    let mut depth = 0usize;
    let mut opened = false;
    for line in text.lines() {
        if !inside && line.trim_start().starts_with(&marker) {
            (inside, depth, opened) = (true, 0, false);
        }
        if !inside {
            out.push("");
            continue;
        }
        out.push(line);
        let code = line.split("//").next().unwrap_or("");
        for c in code.chars() {
            match c {
                '{' => (depth, opened) = (depth + 1, true),
                '}' => depth = depth.saturating_sub(1),
                ';' if !opened => inside = false,
                _ => {}
            }
        }
        if opened && depth == 0 {
            inside = false;
        }
    }
    out.join("\n")
}

/// The lines of one file that break rule 8: the whole of a file under `tests/`, the
/// `#[cfg(test)]` items of any other.
pub fn scan_file(path: &Path, text: &str) -> Vec<String> {
    if in_tests(path) {
        scan_tests(text)
    } else {
        scan_tests(&test_items(text))
    }
}

fn in_tests(path: &Path) -> bool {
    path.components().any(|c| c.as_os_str() == "tests")
}

/// Every file of the workspace that holds tests: `tests/` folders under `crates/` and
/// `examples/`, and source files there with a `#[cfg(test)]` item.
pub fn test_files(root: &Path) -> Vec<PathBuf> {
    let marker = ["#[cfg(", "test)]"].concat();
    let mut out = Vec::new();
    for top in ["crates", "examples"] {
        for file in crate::walk(&root.join(top)) {
            if in_tests(&file) || std::fs::read_to_string(&file).is_ok_and(|t| t.contains(&marker))
            {
                out.push(file);
            }
        }
    }
    out.sort();
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sleep_and_a_grouped_clock_import_are_both_found() {
        let bad = format!(
            "use std::{{thread, time::{{{}, Duration}}}};\nfn t() {{ {}(Duration::ZERO); }}\n",
            imported()[0],
            forbidden()[2],
        );
        assert_eq!(scan_tests(&bad).len(), 2, "{:?}", scan_tests(&bad));
        let good = "use std::rc::Rc;\n// the clock is the fixture's\n\
                    fn t() { let h = FixtureHost::default().with_time(0.0, 0); h.advance(1.0); }";
        assert_eq!(scan_tests(good), Vec::<String>::new());
    }

    #[test]
    fn a_name_inside_a_longer_one_is_not_an_import() {
        assert!(scan_tests("use crate::{InstantReplay, asleep};").is_empty());
    }

    #[test]
    fn one_planted_pattern_is_found_once_wherever_it_is() {
        let mut seed: u64 = 0x005E_ED0F_0A11;
        let mut next = move || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed as usize
        };
        let harmless = [
            "let rt = rt(SRC, Rc::new(DenyAll));",
            "host.advance(1.5);",
            "assert_eq!(local(&rt, \"n\"), Value::Num(0.0));",
            "// the clock is the fixture's",
            "let effects = rt.tick();",
        ];
        let forbidden = forbidden();
        for _ in 0..50 {
            let n = next() % 12 + 1;
            let at = next() % n;
            let p = &forbidden[next() % forbidden.len()];
            let mut lines: Vec<String> = (0..n)
                .map(|_| harmless[next() % harmless.len()].to_string())
                .collect();
            lines.insert(at, format!("let _ = {p};"));
            let found = scan_tests(&lines.join("\n"));
            assert_eq!(found, [format!("{}: {p}", at + 1)]);
        }
    }

    #[test]
    fn a_test_module_in_a_source_file_is_scanned_and_the_rest_is_not() {
        let clock = &forbidden()[0];
        let src = format!(
            "fn now() {{ let _ = {clock}(); }}\n#[cfg(test)]\nmod tests {{\n    #[test]\n    \
             fn t() {{\n        let _ = {clock}();\n    }}\n}}\nfn after() {{ let _ = {clock}(); }}\n"
        );
        let path = Path::new("crates/x/src/lib.rs");
        assert_eq!(scan_file(path, &src), [format!("6: {clock}")]);
        assert_eq!(scan_file(Path::new("crates/x/tests/t.rs"), &src).len(), 3);
        let one = format!(
            "#[cfg(test)]\nuse std::time::{};\nfn f() {{}}\n",
            imported()[0]
        );
        assert_eq!(scan_file(path, &one).len(), 1);
    }

    #[test]
    fn the_workspace_tests_are_hermetic() {
        let root = crate::root();
        let files = test_files(&root);
        assert!(files.len() > 20, "found only {} test files", files.len());
        for f in files {
            let text = std::fs::read_to_string(&f).unwrap_or_default();
            assert_eq!(
                scan_file(&f, &text),
                Vec::<String>::new(),
                "{}",
                f.display()
            );
        }
    }
}
