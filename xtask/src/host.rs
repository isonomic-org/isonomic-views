// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! How an app takes Views in: `views-gpui` and `ui` from git, and one `[patch]` of the
//! component library's git source that points it at the app's own checkout.

use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

/// The git source of the component library, as `crates/ui/Cargo.toml` names it. An app
/// patches exactly this source.
pub const UI_GIT: &str = "https://github.com/isonomic-org/isonomic-ui-kit";

/// The library's former address, which redirects to `UI_GIT`. To cargo it is a source of its
/// own, so an app whose other crates still name it patches it too, to the same checkout.
pub const UI_GIT_FORMER: &str = "https://github.com/isonomic-org/isonomic-ui";

/// The commit `crates/ui/Cargo.toml` pins the component library to.
fn pinned_rev(root: &Path) -> Option<String> {
    let manifest = fs::read_to_string(root.join("crates/ui/Cargo.toml")).ok()?;
    let git = format!("git = \"{UI_GIT}\"");
    let line = manifest
        .lines()
        .find(|l| l.trim_start().starts_with("isonomic-ui") && l.contains(&git))?;
    let rest = line.split("rev = \"").nth(1)?;
    Some(rest.split('"').next()?.to_string())
}

/// `UI_REF` and the rev in `crates/ui/Cargo.toml` name the same commit.
pub fn pin_agrees(root: &Path) -> bool {
    let ui_ref = fs::read_to_string(root.join("UI_REF")).unwrap_or_default();
    let ui_ref = ui_ref.trim();
    match pinned_rev(root) {
        Some(rev) if rev == ui_ref => {
            println!("ui: crates/ui pins {UI_GIT} at {rev}, as UI_REF does");
            true
        }
        Some(rev) => {
            eprintln!("ui: crates/ui pins {rev} but UI_REF says {ui_ref}");
            false
        }
        None => {
            eprintln!("ui: crates/ui/Cargo.toml does not take isonomic-ui from {UI_GIT}");
            false
        }
    }
}

fn run(cmd: &mut Command) -> Option<String> {
    let out = cmd.output().ok()?;
    if !out.status.success() {
        eprintln!("{}", String::from_utf8_lossy(&out.stderr));
        return None;
    }
    Some(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// Make a scratch app next to the repository that depends on `views-gpui` and `ui` from git
/// (this repository at its current commit) and patches the component library to the checkout
/// at `../isonomic-ui`, as an app does (under both the library's address and its former one,
/// with the library's copy of the framework patched in from the same checkout, as
/// `docs/integration.md` shows); resolve it, and check that exactly one copy of the library
/// is linked and that it is the patched one. With `--build`, also build it.
pub fn scratch_host(root: &Path, build: bool) -> bool {
    let ui = std::env::var_os("UI_CHECKOUT")
        .map(PathBuf::from)
        .unwrap_or_else(|| root.join("../isonomic-ui"));
    let Ok(ui) = ui.canonicalize() else {
        eprintln!(
            "scratch-host: no component library checkout at {}",
            ui.display()
        );
        return false;
    };
    let Some(head) = run(Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["rev-parse", "HEAD"]))
    else {
        return false;
    };
    let head = head.trim();
    if run(Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["status", "--porcelain"]))
    .is_some_and(|s| !s.trim().is_empty())
    {
        println!("scratch-host: uncommitted changes are not seen; it takes commit {head}");
    }
    let dir = root.join("target/scratch-host");
    let _ = fs::remove_dir_all(&dir);
    if fs::create_dir_all(dir.join("src")).is_err() {
        return false;
    }
    let views = format!("file://{}", root.display());
    let manifest = format!(
        r#"[package]
name = "scratch-host"
version = "0.0.0"
edition = "2024"
publish = false

[dependencies]
views-gpui = {{ git = "{views}", rev = "{head}" }}
ui = {{ git = "{views}", rev = "{head}" }}

[patch."{UI_GIT}"]
isonomic-ui = {{ path = "{lib}" }}
isonomic-ui-extra = {{ path = "{extra}" }}

[patch."{UI_GIT_FORMER}"]
isonomic-ui = {{ path = "{lib}" }}
isonomic-ui-extra = {{ path = "{extra}" }}

[patch.crates-io]
gpui-pre-macros = {{ path = "{macros}" }}
gpui-pre = {{ path = "{framework}" }}

[workspace]
"#,
        lib = ui.join("crates/ui").display(),
        extra = ui.join("crates/extra").display(),
        macros = ui.join("vendor/gpui-pre-macros").display(),
        framework = ui.join("vendor/gpui-pre").display(),
    );
    let main = "fn main() {\n    let _ = views_gpui::ViewPane::new;\n    let _ = ui::init;\n}\n";
    if fs::write(dir.join("Cargo.toml"), manifest).is_err()
        || fs::write(dir.join("src/main.rs"), main).is_err()
    {
        return false;
    }
    // Start from this repository's lock, as an app that copies the tested set would.
    let _ = fs::copy(root.join("Cargo.lock"), dir.join("Cargo.lock"));
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let manifest_path = dir.join("Cargo.toml");
    for (name, dir) in [
        ("isonomic-ui", "crates/ui"),
        ("isonomic-ui-extra", "crates/extra"),
    ] {
        // An ambiguous inverse package spec also fails when Cargo sees multiple sources.
        let Some(tree) = run(Command::new(&cargo)
            .args(["tree", "-e", "normal", "--prefix", "none", "-i", name])
            .arg("--manifest-path")
            .arg(&manifest_path))
        else {
            eprintln!("scratch-host: cannot resolve {name} in the app");
            return false;
        };
        let prefix = format!("{name} v");
        let copies: Vec<_> = tree.lines().filter(|l| l.starts_with(&prefix)).collect();
        let expected = format!(" ({})", ui.join(dir).display());
        if copies.len() != 1 || !copies[0].ends_with(&expected) {
            eprintln!("scratch-host: expected one {name} at{expected}, found {copies:?}");
            return false;
        }
        println!("scratch-host: views at {head}, one {name} from{expected}");
    }
    if build {
        let ok = Command::new(&cargo)
            .arg("check")
            .arg("--manifest-path")
            .arg(&manifest_path)
            .status()
            .is_ok_and(|s| s.success());
        if !ok {
            eprintln!("scratch-host: the app does not build");
            return false;
        }
        println!("scratch-host: the app builds");
    }
    true
}
