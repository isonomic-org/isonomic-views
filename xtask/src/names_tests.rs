// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Tests of the check that only `ui` names the component library and the framework. The
//! cases use made-up package names; the last ones read the real repository.

use super::*;

fn names() -> BTreeSet<String> {
    ["widget-kit", "widget-kit-base", "paint-core"]
        .into_iter()
        .map(String::from)
        .collect()
}

#[test]
fn a_path_into_the_library_or_the_framework_is_found() {
    let n = names();
    assert_eq!(
        scan_source("use widget_kit::Button;", &n),
        ["1: widget_kit"]
    );
    assert_eq!(
        scan_source("fn f() {\n    let w = paint_core::Window::new();\n}", &n),
        ["2: paint_core"]
    );
    assert_eq!(
        scan_source("extern crate widget_kit_base;", &n),
        ["1: widget_kit_base"]
    );
    assert_eq!(scan_source("use widget_kit as kit;", &n), ["1: widget_kit"]);
    assert_eq!(scan_source("use {ui, paint_core};", &n), ["1: paint_core"]);
}

#[test]
fn comments_strings_and_longer_names_are_left_alone() {
    let n = names();
    for line in [
        "// built on widget_kit::Button",
        "/* paint_core */ fn f() {}",
        r#"let s = "widget_kit::Button";"#,
        "use views_widget_kit::Button;",
        "use widget_kit_extra::Thing;",
        "use ui::Button;",
    ] {
        assert!(scan_source(line, &n).is_empty(), "{line}");
    }
}

#[test]
fn a_manifest_that_depends_on_the_library_is_found() {
    let n = names();
    let found = scan_manifest(
        "[package]\nname = \"views-x\"\n\n[dependencies]\nwidget-kit = \"1\"\nui.workspace = true\n\
         paint = { package = \"paint-core\", version = \"2\" }\n\n[dependencies.widget-kit-base]\n\
         version = \"1\"\n",
        &n,
    );
    assert_eq!(
        found,
        ["5: widget-kit", "7: paint-core", "9: widget-kit-base"]
    );
    let found = scan_manifest(
        "[target.'cfg(unix)'.dev-dependencies]\n\"paint-core\" = \"2\"\n",
        &n,
    );
    assert_eq!(found, ["2: paint-core"]);
}

#[test]
fn a_manifest_that_mentions_the_library_only_in_a_comment_or_a_value_passes() {
    let n = names();
    let text = "# not widget-kit\n[package]\ndescription = \"no widget-kit here\"\n\
                [dependencies]\nui = { path = \"../ui\" } # widget-kit through ui\n";
    assert!(scan_manifest(text, &n).is_empty());
}

#[test]
fn the_names_are_read_from_the_ui_manifest_and_the_lock_file() {
    let manifest = "[package]\nname = \"ui\"\n\n[features]\nx = [\"widget-kit/x\"]\n\n\
                    [dependencies]\n# the one place\n\
                    widget-kit = { git = \"https://example.invalid/kit\" }\n";
    let lock = "[[package]]\nname = \"widget-kit\"\nversion = \"0.1.0\"\ndependencies = [\n \
                \"paint-core\",\n \"widget-kit-base\",\n]\n\n[[package]]\nname = \"paint-core\"\n";
    assert_eq!(forbidden_in(manifest, lock), names());
    assert!(forbidden_in("[dependencies]\n", lock).is_empty());
}

#[test]
fn a_general_crate_the_library_uses_is_not_forbidden() {
    let manifest = "[dependencies]\nwidget-kit = \"1\"\n";
    let lock = "[[package]]\nname = \"widget-kit\"\ndependencies = [\n \"paint-core\",\n \"serde\",\n \
                \"smallvec\",\n \"log\",\n \"windows 0.58.0\",\n]\n";
    let found = forbidden_in(manifest, lock);
    assert_eq!(found, ["paint-core", "widget-kit"].map(String::from).into());
    assert!(scan_source("use serde::Serialize;", &found).is_empty());
}

#[test]
fn a_key_with_package_in_its_name_is_no_rename() {
    let n = names();
    let text = "[dependencies]\npackage-tools = \"1\"\nx = { version = \"1\", features = [\"package\"] }\n\
                y = { version = \"2\", package=\"paint-core\" }\n";
    assert_eq!(scan_manifest(text, &n), ["4: paint-core"]);
}

/// Given the repository as it is, when every package but `ui` is read, then none names the
/// library or the framework, and the check knows more than one name.
#[test]
fn the_repository_passes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("root");
    assert!(forbidden(root).len() >= 2, "{:?}", forbidden(root));
    assert!(files(root).len() > 100, "{} files", files(root).len());
    assert_eq!(check(root), Vec::<String>::new());
}

/// Given a workspace manifest whose `[patch.crates-io]` takes the framework copy from the
/// library's source at the pinned commit, when it is read, then that table is let through,
/// and a patch from anywhere else, or at another commit, is still reported.
#[test]
fn only_the_pinned_framework_patch_is_let_through() {
    let n = names();
    let git = crate::host::UI_GIT;
    let ok = format!(
        "[workspace]\n\n[patch.crates-io]\npaint-core = {{ git = \"{git}\", rev = \"abc\" }}\n"
    );
    assert!(scan_manifest(&framework_patch_removed(&ok, "abc", &[]), &n).is_empty());
    assert_eq!(
        scan_manifest(&framework_patch_removed(&ok, "def", &[]), &n),
        ["4: paint-core"]
    );
    let elsewhere = "[patch.crates-io]\npaint-core = { path = \"../paint\" }\n";
    assert_eq!(
        scan_manifest(&framework_patch_removed(elsewhere, "abc", &[]), &n),
        ["2: paint-core"]
    );
    let mixed = format!("{ok}widget-kit = \"1\"\n");
    assert_eq!(
        scan_manifest(&framework_patch_removed(&mixed, "abc", &[]), &n).len(),
        2
    );
    let library = ["paint-core".to_string()];
    let lib_patched = framework_patch_removed(&ok, "abc", &library);
    assert_eq!(scan_manifest(&lib_patched, &n), ["4: paint-core"]);
}
