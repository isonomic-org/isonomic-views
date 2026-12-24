// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Tests for rule 5: only the `ui` crate names the component library, and nothing else
//! names the framework or the library. The names are not written here: they are read from
//! `crates/ui/Cargo.toml` and `Cargo.lock`, so the file names no other product. Reads only
//! files inside the repository; starts no process and opens no connection.

use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_default()
}

fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_default()
}

/// The package the `ui` crate re-exports: the one dependency in its manifest.
fn library() -> String {
    let manifest = read(&root().join("crates/ui/Cargo.toml"));
    let deps = manifest
        .split("[dependencies]")
        .nth(1)
        .expect("ui has dependencies");
    let line = deps
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty() && !l.starts_with('#'))
        .expect("one dependency");
    line.split(['=', ' '])
        .next()
        .unwrap_or_default()
        .to_string()
}

/// The workspace manifest without its `[patch.crates-io]` table, after checking that each
/// entry there takes a package from the library's git source at the commit in `UI_REF`, as
/// `crates/ui` does: the one place outside `ui` that cargo lets patch the framework copy.
fn without_framework_patch(text: &str) -> String {
    let Some((head, rest)) = text.split_once("\n[patch.crates-io]\n") else {
        return text.to_string();
    };
    let ui = read(&root().join("crates/ui/Cargo.toml"));
    let source = ui
        .lines()
        .find(|l| l.trim_start().starts_with(&library()) && l.contains("git = "))
        .and_then(|l| l.split("git = \"").nth(1))
        .and_then(|r| r.split('"').next())
        .expect("ui takes the library from git");
    let rev = read(&root().join("UI_REF"));
    let want = format!("{{ git = \"{source}\", rev = \"{}\" }}", rev.trim());
    let (table, tail) = rest.split_once("\n[").unwrap_or((rest, ""));
    for line in table.lines().map(str::trim) {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (key, value) = line.split_once('=').expect("an entry");
        assert_ne!(key.trim(), library(), "the library patched from crates.io");
        assert_eq!(value.trim(), want, "a patch from elsewhere: {line}");
    }
    format!("{head}[{tail}")
}

/// The library and every package it depends on directly, from `Cargo.lock`, except its own
/// parts; as crate paths (`-` becomes `_`).
fn forbidden() -> BTreeSet<String> {
    let lib = library();
    let lock = read(&root().join("Cargo.lock"));
    let block = lock
        .split("[[package]]")
        .find(|b| b.contains(&format!("name = \"{lib}\"")))
        .expect("the library is locked");
    let mut names: BTreeSet<String> = block
        .split("dependencies = [")
        .nth(1)
        .unwrap_or_default()
        .split(']')
        .next()
        .unwrap_or_default()
        .split(',')
        .map(|d| {
            d.trim()
                .trim_matches('"')
                .split(' ')
                .next()
                .unwrap_or_default()
        })
        .filter(|d| !d.is_empty() && !d.starts_with(&lib))
        .map(str::to_string)
        .collect();
    names.insert(lib);
    names.into_iter().map(|n| n.replace('-', "_")).collect()
}

/// Every `.rs` file under the `src` folders of the workspace crates and xtask, except `ui`.
fn sources() -> Vec<PathBuf> {
    fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
        for e in fs::read_dir(dir).into_iter().flatten().flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(&p, out);
            } else if p.extension().is_some_and(|x| x == "rs") {
                out.push(p);
            }
        }
    }
    let mut out = Vec::new();
    for e in fs::read_dir(root().join("crates"))
        .into_iter()
        .flatten()
        .flatten()
    {
        if e.file_name() != "ui" {
            walk(&e.path().join("src"), &mut out);
        }
    }
    walk(&root().join("xtask/src"), &mut out);
    out
}

/// Given every crate manifest in the workspace, when its dependencies
/// are read, then only `crates/ui` names the component library.
#[test]
fn only_the_ui_crate_depends_on_the_library() {
    let lib = library();
    assert!(!lib.is_empty());
    let mut manifests = vec![root().join("xtask/Cargo.toml"), root().join("Cargo.toml")];
    for e in fs::read_dir(root().join("crates"))
        .expect("crates")
        .flatten()
    {
        if e.file_name() != "ui" {
            manifests.push(e.path().join("Cargo.toml"));
        }
    }
    for m in manifests {
        let mut text = read(&m);
        if m == root().join("Cargo.toml") {
            text = without_framework_patch(&text);
        }
        assert!(!text.contains(&lib), "{m:?} names the library");
    }
}

/// Given every source file outside `crates/ui`, when it is searched for
/// a path into the library or into a framework package the library depends on, then none is
/// found.
#[test]
fn no_source_outside_ui_reaches_the_framework_directly() {
    let names = forbidden();
    assert!(names.len() >= 2, "{names:?}");
    let files = sources();
    assert!(files.len() > 20, "{} files", files.len());
    for f in files {
        let text = read(&f);
        for n in &names {
            assert!(!text.contains(&format!("{n}::")), "{f:?} names {n}");
        }
    }
}
