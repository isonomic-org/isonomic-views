// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `cargo xtask writability`: score the answers collected for each brief in `qa/writability`
//! for the current catalog version, print the table and write it into
//! `qa/writability/scores.tsv`, keeping the rows of other catalog versions.

use std::{fs, path::Path};

use views_catalog::{Brief, Summary, TABLE_HEADER, VERSION, score, table_row};

/// The briefs, by file stem, sorted.
pub fn briefs(root: &Path) -> Vec<Brief> {
    let dir = root.join("qa/writability/briefs");
    let mut out: Vec<Brief> = (fs::read_dir(&dir).into_iter().flatten().flatten())
        .filter_map(|e| {
            let p = e.path();
            let name = p.file_stem()?.to_str()?.to_string();
            Some(Brief::parse(&name, &fs::read_to_string(&p).ok()?))
        })
        .collect();
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

/// The answers collected for `brief` under catalog `version`, in file order.
pub fn answers(root: &Path, version: &str, brief: &str) -> Vec<String> {
    let dir = root
        .join("qa/writability/answers")
        .join(version)
        .join(brief);
    let mut files: Vec<_> = (fs::read_dir(&dir).into_iter().flatten().flatten())
        .map(|e| e.path())
        .collect();
    files.sort();
    files
        .iter()
        .filter_map(|p| fs::read_to_string(p).ok())
        .collect()
}

/// The table for the current catalog version, and whether every brief passes.
pub fn table(root: &Path) -> (Vec<String>, bool) {
    let mut rows = Vec::new();
    let mut ok = true;
    for b in briefs(root) {
        let scores: Vec<_> = answers(root, VERSION, &b.name)
            .iter()
            .map(|a| score(&b, a))
            .collect();
        let s = Summary::of(&scores);
        ok &= s.passes();
        rows.push(table_row(VERSION, &b.name, &s));
    }
    (rows, ok)
}

pub fn run(root: &Path) -> bool {
    let (rows, ok) = table(root);
    let path = root.join("qa/writability/scores.tsv");
    let old = fs::read_to_string(&path).unwrap_or_default();
    let mut lines: Vec<String> = (old.lines().skip(1))
        .filter(|l| !l.starts_with(&format!("{VERSION}\t")))
        .map(str::to_string)
        .collect();
    lines.extend(rows.iter().cloned());
    lines.sort();
    let text = format!("{TABLE_HEADER}\n{}\n", lines.join("\n"));
    println!("{TABLE_HEADER}");
    for r in &rows {
        println!("{r}");
    }
    if let Err(e) = fs::write(&path, text) {
        eprintln!("{}: {e}", path.display());
        return false;
    }
    if !ok {
        eprintln!("writability: a brief fails; see the passed column");
    }
    ok
}
