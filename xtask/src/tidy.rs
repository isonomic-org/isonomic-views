// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! What must not be in the repository, as far as a pattern can tell: no account number,
//! storage address, key, token or home folder in any text of the repository, nor in the
//! branch name or the pull request's title and text. Each rule is a line of data with a
//! reason. A finding names the place and the rule, never the text it matched, so the log
//! stays clean.

use std::{fs, path::Path};

/// One thing that must not appear.
pub struct Rule {
    pub id: &'static str,
    pub reason: &'static str,
    /// Whether a line holds it.
    pub hit: fn(&str) -> bool,
}

pub const RULES: &[Rule] = &[
    Rule {
        id: "private-key",
        reason: "a private key",
        hit: private_key,
    },
    Rule {
        id: "access-key",
        reason: "a cloud access key id or an access token",
        hit: access_key,
    },
    Rule {
        id: "account-number",
        reason: "a twelve-digit account number",
        hit: account_number,
    },
    Rule {
        id: "storage-address",
        reason: "a storage address (a URL scheme other than the web's, mail, files or git)",
        hit: storage_address,
    },
    Rule {
        id: "home-path",
        reason: "an absolute path into someone's home folder",
        hit: home_path,
    },
];

/// Files not read: the samples the rules are tested on.
pub const NOT_READ: &[&str] = &["xtask/src/tidy_tests.rs"];

/// The rules `line` breaks.
pub fn scan_line(line: &str) -> Vec<&'static Rule> {
    RULES.iter().filter(|r| (r.hit)(line)).collect()
}

/// Findings in a text, as `where:line: id (reason)`.
pub fn scan_text(place: &str, text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for (n, line) in text.lines().enumerate() {
        for r in scan_line(line) {
            out.push(format!("{place}:{}: {} ({})", n + 1, r.id, r.reason));
        }
    }
    out
}

/// Every text file under `root`, but build output and the repository's own store.
pub fn files(root: &Path) -> Vec<std::path::PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for e in fs::read_dir(&dir).into_iter().flatten().flatten() {
            let p = e.path();
            let name = e.file_name().to_string_lossy().into_owned();
            if matches!(name.as_str(), "target" | ".git" | "node_modules") {
                continue;
            }
            if p.is_dir() {
                stack.push(p);
            } else {
                out.push(p);
            }
        }
    }
    out.sort();
    out
}

/// Findings in every text file under `root`. A file with a NUL near its start is not text.
pub fn scan_tree(root: &Path) -> (usize, Vec<String>) {
    let mut read = 0;
    let mut out = Vec::new();
    for p in files(root) {
        let Ok(bytes) = fs::read(&p) else { continue };
        if bytes.iter().take(8000).any(|b| *b == 0) {
            continue;
        }
        let place = p.strip_prefix(root).unwrap_or(&p).display().to_string();
        if NOT_READ.contains(&place.replace('\\', "/").as_str()) {
            continue;
        }
        read += 1;
        out.extend(scan_text(&place, &String::from_utf8_lossy(&bytes)));
    }
    (read, out)
}

/// The branch name and the pull request's title and text, when a CI run gives them.
pub fn scan_change(head_ref: Option<String>, event: Option<String>) -> Vec<String> {
    let mut out = Vec::new();
    if let Some(b) = head_ref.filter(|b| !b.is_empty()) {
        out.extend(scan_text("branch name", &b));
    }
    let event: serde_json::Value = event
        .and_then(|e| serde_json::from_str(&e).ok())
        .unwrap_or_default();
    for field in ["title", "body"] {
        if let Some(t) = event["pull_request"][field].as_str() {
            out.extend(scan_text(&format!("pull request {field}"), t));
        }
    }
    out
}

fn private_key(line: &str) -> bool {
    // Written in two parts so this file does not hold the header itself.
    let (begin, end) = (concat!("-----", "BEGIN "), concat!("PRIVATE ", "KEY-----"));
    line.find(begin)
        .is_some_and(|i| line[i..].contains(end) && line[i..].len() < 80)
}

fn access_key(line: &str) -> bool {
    let b = line.as_bytes();
    let word = |i: usize| i == 0 || !b[i - 1].is_ascii_alphanumeric();
    let run = |from: usize, ok: fn(&u8) -> bool| b[from..].iter().take_while(|c| ok(c)).count();
    (0..b.len()).any(|i| {
        if !line.is_char_boundary(i) || !word(i) {
            return false;
        }
        let rest = &line[i..];
        let upper = |c: &u8| c.is_ascii_uppercase() || c.is_ascii_digit();
        let token = |c: &u8| c.is_ascii_alphanumeric();
        ((rest.starts_with("AKIA") || rest.starts_with("ASIA")) && run(i + 4, upper) == 16)
            || (["ghp_", "gho_", "ghs_", "ghu_"]
                .iter()
                .any(|p| rest.starts_with(p))
                && run(i + 4, token) >= 30)
    })
}

fn account_number(line: &str) -> bool {
    let lower = line.to_ascii_lowercase();
    if !(lower.contains("account") || lower.contains("arn:")) {
        return false;
    }
    let b = line.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i].is_ascii_digit() {
            let start = i;
            while i < b.len() && b[i].is_ascii_digit() {
                i += 1;
            }
            let alone = |j: Option<&u8>| j.is_none_or(|c| !c.is_ascii_alphanumeric() && *c != b'_');
            if i - start == 12 && alone(start.checked_sub(1).map(|s| &b[s])) && alone(b.get(i)) {
                return true;
            }
        } else {
            i += 1;
        }
    }
    false
}

/// Schemes a text may name.
const SCHEMES: [&str; 11] = [
    "http",
    "https",
    "mailto",
    "file",
    "git",
    "git+https",
    "registry+https",
    "sparse+https",
    "ssh",
    "ws",
    "wss",
];

fn storage_address(line: &str) -> bool {
    line.match_indices("://").any(|(i, _)| {
        let head = &line[..i];
        let start = head
            .rfind(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '+' | '.' | '-')))
            .map_or(0, |s| s + 1);
        let scheme = head[start..].to_ascii_lowercase();
        scheme.starts_with(|c: char| c.is_ascii_alphabetic()) && !SCHEMES.contains(&scheme.as_str())
    })
}

fn home_path(line: &str) -> bool {
    let named = |rest: &str| {
        let name: String = rest
            .chars()
            .take_while(|c| c.is_alphanumeric() || matches!(c, '.' | '_' | '-'))
            .collect();
        !name.is_empty() && rest[name.len()..].starts_with(['/', '\\'])
    };
    ["/Users/", "/home/", "\\Users\\"].iter().any(|p| {
        line.match_indices(p)
            .any(|(i, _)| named(&line[i + p.len()..]))
    })
}

#[cfg(test)]
#[path = "tidy_tests.rs"]
mod tests;
