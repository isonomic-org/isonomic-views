// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Rule 5: only the `ui` crate names the component library; nothing else names the library
//! or the UI framework it is built on. The names are not written here. They are read from the
//! repository: the packages `crates/ui/Cargo.toml` depends on are the library, and the
//! packages those depend on directly, from `Cargo.lock`, are its parts and the framework.
//!
//! The check reads every workspace package but `crates/ui`, the workspace's own tools
//! included:
//! - in each `.rs` file (sources, tests, benches, examples, binaries), with comments and
//!   string literals blanked out, any identifier that is one of the names written as a crate
//!   path (`-` becomes `_`), wherever it stands: `use name::…`, `name::f()`, `extern crate
//!   name`, `use {ui, name}`; no such identifier has a use of its own outside `ui`;
//! - in each `Cargo.toml`, a dependency key or a `package = "…"` that is one of the names,
//!   in any table (`[dependencies]`, `[dev-dependencies]`, `[workspace.dependencies]`, a
//!   target's dependencies, `[patch]`).
//!
//! One table is let through: the workspace's `[patch.crates-io]`, when each of its entries
//! takes the library's copy of the framework from the library's own git source at the commit
//! in `UI_REF`. Cargo reads a patch only in the workspace manifest, and the library asks the
//! app to patch its copy in there ([`framework_patch_removed`]).
//!
//! General-purpose crates the library happens to depend on directly (serialization, logging,
//! small collections and the like) are never forbidden: the workspace may use them in its own
//! right. They are listed in [`GENERAL`].

use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
};

/// Crates of general use that are never forbidden, even when the library depends on one
/// directly. Names as `Cargo.lock` writes them, without a version.
pub const GENERAL: &[&str] = &[
    "aho-corasick",
    "anyhow",
    "async-channel",
    "async-task",
    "bitflags",
    "chrono",
    "futures",
    "getrandom",
    "image",
    "instant",
    "itertools",
    "libc",
    "log",
    "markdown",
    "num-traits",
    "objc2",
    "once_cell",
    "parking_lot",
    "paste",
    "rand",
    "raw-window-handle",
    "regex",
    "schemars",
    "serde",
    "serde_json",
    "serde_repr",
    "smallvec",
    "smol",
    "thiserror",
    "tracing",
    "unicode-segmentation",
    "unicode-width",
    "url",
    "uuid",
    "web-time",
    "windows",
];

/// The dependency keys of a manifest's `[dependencies]` table.
fn dependency_keys(manifest: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut inside = false;
    for line in manifest.lines().map(str::trim) {
        if line.starts_with('[') {
            inside = line == "[dependencies]";
            continue;
        }
        if inside && !line.is_empty() && !line.starts_with('#') {
            out.extend(key_of(line));
        }
    }
    out
}

/// The key of a `key = value` or `key.field = value` line.
fn key_of(line: &str) -> Option<String> {
    let (key, _) = line.split_once('=')?;
    let key = key.trim().split('.').next()?.trim().trim_matches('"');
    (!key.is_empty()).then(|| key.to_string())
}

/// The direct dependencies of `package` in a lock file.
fn locked_deps(lock: &str, package: &str) -> Vec<String> {
    let want = format!("name = \"{package}\"");
    let Some(block) = lock
        .split("[[package]]")
        .find(|b| b.lines().any(|l| l.trim() == want))
    else {
        return vec![];
    };
    let Some(list) = block.split("dependencies = [").nth(1) else {
        return vec![];
    };
    let list = list.split(']').next().unwrap_or_default();
    // A package locked in two versions is written `name version`.
    list.split(',')
        .filter_map(|d| d.trim().trim_matches('"').split(' ').next())
        .filter(|d| !d.is_empty())
        .map(str::to_string)
        .collect()
}

/// The package names of the library and the framework, as `Cargo.toml` and `Cargo.lock`
/// write them: what `ui` depends on, and what that depends on directly.
pub fn forbidden(root: &Path) -> BTreeSet<String> {
    let manifest = fs::read_to_string(root.join("crates/ui/Cargo.toml")).unwrap_or_default();
    let lock = fs::read_to_string(root.join("Cargo.lock")).unwrap_or_default();
    forbidden_in(&manifest, &lock)
}

/// The same from the text of the `ui` manifest and of the lock file.
pub fn forbidden_in(manifest: &str, lock: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for lib in dependency_keys(manifest) {
        let deps = locked_deps(lock, &lib);
        out.extend(deps.into_iter().filter(|d| !GENERAL.contains(&d.as_str())));
        out.insert(lib);
    }
    out
}

/// Each identifier that is one of `names` as a crate path, in code with comments and
/// strings blanked out, as `line: name`.
pub fn scan_source(text: &str, names: &BTreeSet<String>) -> Vec<String> {
    let paths: BTreeSet<String> = names.iter().map(|n| n.replace('-', "_")).collect();
    let (_, code) = crate::theme::strip(text);
    let mut out = Vec::new();
    for (i, line) in code.lines().enumerate() {
        let idents = line.split(|c: char| !(c.is_alphanumeric() || c == '_'));
        for id in idents.filter(|id| paths.contains(*id)) {
            out.push(format!("{}: {id}", i + 1));
        }
    }
    out
}

/// Each dependency key or `package = "…"` in a manifest that is one of `names`, as
/// `line: name`.
pub fn scan_manifest(text: &str, names: &BTreeSet<String>) -> Vec<String> {
    let mut out = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let line = line.split('#').next().unwrap_or_default().trim();
        if line.starts_with('[') {
            // A table named for a dependency: `[dependencies.name]`, `[patch.x.name]`.
            let parts = line.trim_matches(['[', ']']).split('.');
            for p in parts.map(|p| p.trim().trim_matches('"')) {
                if names.contains(p) {
                    out.push(format!("{}: {p}", i + 1));
                }
            }
            continue;
        }
        let mut found: Vec<String> = key_of(line).into_iter().collect();
        // `alias = { package = "name", … }`: the package a key stands for, read from the
        // value only, as a field of its own (after `{` or `,`).
        let value = line.split_once('=').map_or("", |(_, v)| v);
        for field in value.split(['{', ',']).map(str::trim) {
            let Some(rest) = field.strip_prefix("package") else {
                continue;
            };
            let rest = rest.trim_start();
            let name = (rest.strip_prefix('='))
                .map(str::trim_start)
                .and_then(|r| r.strip_prefix('"'))
                .and_then(|r| r.split('"').next());
            found.extend(name.map(str::to_string));
        }
        for name in found.into_iter().filter(|n| names.contains(n)) {
            out.push(format!("{}: {name}", i + 1));
        }
    }
    out
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in fs::read_dir(dir).into_iter().flatten().flatten() {
        // A link could lead out of the repository or round in a circle.
        if e.file_type().is_ok_and(|t| t.is_symlink()) {
            continue;
        }
        let p = e.path();
        let name = e.file_name();
        if p.is_dir() && name != "target" && !name.to_string_lossy().starts_with('.') {
            walk(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") || name == "Cargo.toml" {
            out.push(p);
        }
    }
}

/// Every `.rs` file and manifest the check reads: the workspace's own manifest, and each
/// package under `crates`, `examples` and `xtask` but `crates/ui`.
pub fn files(root: &Path) -> Vec<PathBuf> {
    let mut out = vec![root.join("Cargo.toml")];
    for group in ["crates", "examples"] {
        for e in fs::read_dir(root.join(group))
            .into_iter()
            .flatten()
            .flatten()
        {
            if !(group == "crates" && e.file_name() == "ui") && e.path().is_dir() {
                walk(&e.path(), &mut out);
            }
        }
    }
    walk(&root.join("xtask"), &mut out);
    out.sort();
    out
}

/// Every place that breaks the rule, as `file:line: name`. Also a line when no name could
/// be read, so that a broken manifest does not pass in silence.
pub fn check(root: &Path) -> Vec<String> {
    let names = forbidden(root);
    if names.is_empty() {
        return vec!["crates/ui/Cargo.toml: no dependency found to check against".into()];
    }
    let ui_ref = fs::read_to_string(root.join("UI_REF")).unwrap_or_default();
    let ui = fs::read_to_string(root.join("crates/ui/Cargo.toml")).unwrap_or_default();
    let library = dependency_keys(&ui);
    let mut out = Vec::new();
    for file in files(root) {
        let mut text = fs::read_to_string(&file).unwrap_or_default();
        if file == root.join("Cargo.toml") {
            text = framework_patch_removed(&text, ui_ref.trim(), &library);
        }
        let found = match file.extension().is_some_and(|x| x == "rs") {
            true => scan_source(&text, &names),
            false => scan_manifest(&text, &names),
        };
        for f in found {
            out.push(format!("{}:{f}", file.display()));
        }
    }
    out
}

/// The workspace manifest with its `[patch.crates-io]` table blanked, line for line, when
/// every entry in it is `name = { git = "<the library's source>", rev = "<rev>" }`;
/// otherwise the text as it is, so that any other patch is still reported.
/// An entry that names a package the `ui` manifest depends on (the library itself) is never
/// let through: the library is patched only under its git source.
pub fn framework_patch_removed(text: &str, rev: &str, library: &[String]) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let Some(start) = lines.iter().position(|l| l.trim() == "[patch.crates-io]") else {
        return text.to_string();
    };
    let end = (start + 1..lines.len())
        .find(|&i| lines[i].trim_start().starts_with('['))
        .unwrap_or(lines.len());
    let want = format!("{{ git = \"{}\", rev = \"{rev}\" }}", crate::host::UI_GIT);
    let entries: Vec<&str> = lines[start + 1..end]
        .iter()
        .map(|l| l.split('#').next().unwrap_or_default().trim())
        .filter(|l| !l.is_empty())
        .collect();
    let allowed = !rev.is_empty()
        && !entries.is_empty()
        && entries.iter().all(|l| {
            l.split_once('=').is_some_and(|(k, v)| {
                v.trim() == want && !library.iter().any(|lib| lib == k.trim().trim_matches('"'))
            })
        });
    if !allowed {
        return text.to_string();
    }
    let mut out: Vec<&str> = lines.clone();
    for line in &mut out[start..end] {
        *line = "";
    }
    out.join("\n")
}

#[cfg(test)]
#[path = "names_tests.rs"]
mod tests;
