// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Repository tasks: `cargo xtask <screenshots|report|guide [--check]|deps|tidy|scratch-host>`.

mod generated;
mod hermetic;
mod host;
mod layers;
mod names;
mod theme;
mod tidy;

use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
    process::{Command, ExitCode},
};

/// The crates that must build and test anywhere, with no UI framework and no I/O, in layer
/// order: each depends only on those before it (see `layers`).
const HEADLESS: &[&str] = &[
    "views-expr",
    "views-markup",
    "views-ir",
    "views-runtime",
    "views-catalog",
    "views-artifacts",
];

/// Everything the headless crates may depend on, transitively (normal dependencies).
const ALLOWED: &[&str] = &[
    "views-expr",
    "views-markup",
    "views-ir",
    "views-runtime",
    "views-catalog",
    "views-artifacts",
    "serde",
    "serde_core",
    "serde_derive",
    "serde_json",
    "itoa",
    "ryu",
    "zmij",
    "memchr",
    "proc-macro2",
    "quote",
    "syn",
    "unicode-ident",
    // serde_json's ordered maps, enabled through feature unification with the UI crates.
    "indexmap",
    "hashbrown",
    "equivalent",
    "foldhash",
];

/// Source patterns the headless crates may not contain.
const FORBIDDEN: &[&str] = &[
    "std::net",
    "std::fs",
    "std::process",
    "std::env",
    "TcpStream",
    "UdpSocket",
    "Command::new",
    "File::open",
    "File::create",
    "env::var",
];

/// `CI` is set, and not `0` or `false`.
fn under_ci() -> bool {
    std::env::var("CI").is_ok_and(|v| !matches!(v.trim(), "" | "0" | "false"))
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_default()
}

fn main() -> ExitCode {
    let task = std::env::args().nth(1).unwrap_or_default();
    let ok = match task.as_str() {
        "screenshots" => screenshots(),
        "report" => report(),
        "guide" if std::env::args().any(|a| a == "--check") => generated::check(&root()),
        // Under CI the files are written for the run and the committed digests must match.
        "guide" if under_ci() => generated::write_files(&root()) && generated::check(&root()),
        "guide" => generated::write(&root()),
        "deps" => deps(),
        "tidy" => tidy(),
        "scratch-host" => host::scratch_host(&root(), std::env::args().any(|a| a == "--build")),
        _ => {
            eprintln!(
                "usage: cargo xtask <screenshots|report|guide [--check]|deps|tidy|scratch-host [--build]>"
            );
            false
        }
    };
    if ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn cargo() -> Command {
    let mut c = Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".into()));
    c.current_dir(root());
    c
}

fn corpus() -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = fs::read_dir(root().join("corpus"))
        .map(|d| {
            d.filter_map(|e| e.ok())
                .map(|e| e.path())
                .filter(|p| p.extension().is_some_and(|x| x == "view"))
                .collect()
        })
        .unwrap_or_default();
    v.sort();
    v
}

/// The views drawn in the conversation tier, in `corpus/conversation`.
fn conversation_corpus() -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = fs::read_dir(root().join("corpus/conversation"))
        .map(|d| {
            d.filter_map(|e| e.ok())
                .map(|e| e.path())
                .filter(|p| p.extension().is_some_and(|x| x == "view"))
                .collect()
        })
        .unwrap_or_default();
    v.sort();
    v
}

/// Render every corpus view offscreen in light and dark into target/screenshots.
fn screenshots() -> bool {
    let out = root().join("target/screenshots");
    let mut c = cargo();
    c.args([
        "run",
        "--locked",
        "--quiet",
        "-p",
        "views-gpui",
        "--features",
        "headless",
        "--bin",
        "views-shots",
        "--",
    ])
    .arg(&out)
    .args(corpus())
    .args(conversation_corpus());
    c.status().is_ok_and(|s| s.success())
}

/// Timings for a 500-node view and streamed patches. A release build, except under CI
/// (`CI` set, and not `0` or `false`), where the build the screenshots made is reused so the check stays quick: there
/// the report checks that every view draws and streams in whole, and its timings only inform.
fn report() -> bool {
    let ci = under_ci();
    let mut c = cargo();
    c.args(["run", "--locked", "--quiet"]);
    if !ci {
        c.arg("--release");
    }
    c.args([
        "-p",
        "views-gpui",
        "--features",
        "headless",
        "--bin",
        "views-report",
    ]);
    c.status().is_ok_and(|s| s.success())
}

/// The headless crates' dependency closure must stay inside the allow-list, and their source
/// must not touch the network, files or processes. No test reads the real clock (rule 8).
/// Inside the renderer only `style.rs` reads the theme or names icons, and only `ui` names
/// the library or the framework (rule 5).
fn deps() -> bool {
    let mut ok = host::pin_agrees(&root());
    ok &= hermetic_tests();
    ok &= headless_deps();
    ok &= theme_reads();
    ok &= library_names();
    ok &= tidy();
    ok
}

/// No account number, storage address, key or home folder in the repository's text, the
/// branch name or the pull request (rule 10). Part of `deps`, so CI runs it.
fn tidy() -> bool {
    let (read, mut found) = tidy::scan_tree(&root());
    found.extend(tidy::scan_change(
        std::env::var("GITHUB_HEAD_REF").ok(),
        std::env::var("GITHUB_EVENT_PATH")
            .ok()
            .and_then(|p| fs::read_to_string(p).ok()),
    ));
    for f in &found {
        eprintln!("{f} (rule 10)");
    }
    if found.is_empty() {
        println!(
            "tidy: {read} files, the branch and the pull request, {} rules, nothing found",
            tidy::RULES.len()
        );
    }
    found.is_empty()
}

/// No package but `ui` names the component library or the framework (rule 5).
fn library_names() -> bool {
    let bad = names::check(&root());
    for found in &bad {
        eprintln!("{found} (rule 5: reach the library through the ui crate)");
    }
    if !bad.is_empty() {
        let names: Vec<String> = names::forbidden(&root()).into_iter().collect();
        eprintln!("names: only ui may name {}", names.join(", "));
    }
    if bad.is_empty() {
        println!(
            "names: {} files, only ui names the library ({} packages)",
            names::files(&root()).len(),
            names::forbidden(&root()).len()
        );
    }
    bad.is_empty()
}

/// No renderer file but `style.rs` reads the library's theme or names its icon set.
fn theme_reads() -> bool {
    let bad = theme::check(&root());
    for found in &bad {
        eprintln!("{found} (rule 5: draw with style::Tokens, ask style for icons)");
    }
    if bad.is_empty() {
        println!(
            "renderer: {} files, only style.rs reads the theme",
            theme::renderer_files(&root()).len()
        );
    }
    bad.is_empty()
}

/// Every test file is free of the network, the real clock and real waiting.
fn hermetic_tests() -> bool {
    let mut ok = true;
    let files = hermetic::test_files(&root());
    for file in &files {
        let text = fs::read_to_string(file).unwrap_or_default();
        for found in hermetic::scan_file(file, &text) {
            eprintln!(
                "{}:{found} (rule 8: move time with the fixture clock)",
                file.display()
            );
            ok = false;
        }
    }
    if ok {
        println!("tests: {} files, none reads the real clock", files.len());
    }
    ok
}

fn headless_deps() -> bool {
    let out = match cargo()
        .args(["metadata", "--locked", "--format-version", "1"])
        .output()
    {
        Ok(o) if o.status.success() => o,
        _ => {
            eprintln!("cargo metadata failed");
            return false;
        }
    };
    let meta: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap_or_default();
    let mut names: BTreeMap<String, String> = BTreeMap::new();
    for p in meta["packages"].as_array().into_iter().flatten() {
        names.insert(
            p["id"].as_str().unwrap_or("").into(),
            p["name"].as_str().unwrap_or("").into(),
        );
    }
    let mut graph: BTreeMap<String, Vec<String>> = BTreeMap::new();
    // Direct dependencies of every kind, by name, for the layer order.
    let mut direct: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for n in meta["resolve"]["nodes"].as_array().into_iter().flatten() {
        let id = n["id"].as_str().unwrap_or("");
        direct.insert(
            names.get(id).cloned().unwrap_or_default(),
            n["deps"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|d| d["pkg"].as_str())
                .filter_map(|d| names.get(d).cloned())
                .collect(),
        );
        let deps = n["deps"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|d| {
                d["dep_kinds"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .any(|k| k["kind"].is_null())
            })
            .filter_map(|d| d["pkg"].as_str().map(String::from))
            .collect();
        graph.insert(n["id"].as_str().unwrap_or("").into(), deps);
    }
    let members: BTreeSet<String> = meta["workspace_members"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|m| m.as_str().and_then(|m| names.get(m)).cloned())
        .collect();
    let broken = layers::breaks(HEADLESS, &direct, |n| members.contains(n));
    for (krate, dep) in &broken {
        eprintln!("{krate}: depends on {dep}, which is not below it (rules 3 and 4)");
    }
    if broken.is_empty() {
        println!(
            "layers: {}, each on those before it only",
            HEADLESS.join(" < ")
        );
    }
    let mut ok = broken.is_empty();
    for krate in HEADLESS {
        let Some(start) = names
            .iter()
            .find(|(_, n)| n == krate)
            .map(|(id, _)| id.clone())
        else {
            eprintln!("{krate}: not found in the workspace");
            ok = false;
            continue;
        };
        let mut seen = BTreeSet::new();
        let mut stack = vec![start];
        while let Some(id) = stack.pop() {
            if seen.insert(id.clone()) {
                stack.extend(graph.get(&id).cloned().unwrap_or_default());
            }
        }
        let bad: Vec<&String> = seen
            .iter()
            .filter_map(|id| names.get(id))
            .filter(|n| !ALLOWED.contains(&n.as_str()))
            .collect();
        if bad.is_empty() {
            println!("{krate}: {} crates in the closure, all allowed", seen.len());
        } else {
            eprintln!("{krate}: dependencies outside the allow-list: {bad:?}");
            ok = false;
        }
        let src = root().join("crates").join(krate).join("src");
        for file in walk(&src) {
            let text = fs::read_to_string(&file).unwrap_or_default();
            for pat in FORBIDDEN {
                if text.contains(pat) {
                    eprintln!("{}: uses {pat}", file.display());
                    ok = false;
                }
            }
        }
    }
    ok
}

fn walk(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for e in fs::read_dir(dir).into_iter().flatten().flatten() {
        let p = e.path();
        if p.is_dir() {
            out.extend(walk(&p));
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
    out
}
