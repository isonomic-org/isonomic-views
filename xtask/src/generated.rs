// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `cargo xtask guide`: the authoring guide in its long and short forms, the JSON Schema and
//! the icon list, generated from the catalog into `target/generated`. Each is over the 20 KB
//! file limit, so they are not committed; `docs/generated.sha256` is, with the SHA-256 of
//! each, and `--check`, the task under CI (one of the required checks) and a test fail when a
//! change to the catalog or the corpus leaves it stale.

use std::{fs, path::Path};

use serde_json::{Map, Value};
use sha2::{Digest, Sha256};

/// Where the files go, under the repository.
pub const DIR: &str = "target/generated";
/// The committed digests, under the repository.
pub const MANIFEST: &str = "docs/generated.sha256";

/// Every generated file: its name and its text.
pub fn outputs(root: &Path) -> Vec<(&'static str, String)> {
    let examples: Vec<(String, String)> = views_catalog::GUIDE_EXAMPLES
        .iter()
        .map(|n| {
            let path = root.join("corpus").join(format!("{n}.view"));
            (n.to_string(), fs::read_to_string(path).unwrap_or_default())
        })
        .collect();
    let refs: Vec<(&str, &str)> = examples
        .iter()
        .map(|(a, b)| (a.as_str(), b.as_str()))
        .collect();
    let schema = sorted(views_catalog::json_schema());
    vec![
        ("authoring-guide.txt", views_catalog::authoring_guide(&refs)),
        (
            "authoring-guide-short.txt",
            views_catalog::authoring_guide_short(),
        ),
        (
            "catalog.schema.json",
            serde_json::to_string_pretty(&schema).unwrap_or_default() + "\n",
        ),
        ("icons.txt", views_catalog::icons().join("\n") + "\n"),
    ]
}

/// `value` with the keys of every object in order, so the text is the same whichever map
/// type `serde_json` was built with.
fn sorted(value: Value) -> Value {
    match value {
        Value::Object(m) => {
            let mut pairs: Vec<(String, Value)> = m.into_iter().collect();
            pairs.sort_by(|a, b| a.0.cmp(&b.0));
            Value::Object(
                pairs
                    .into_iter()
                    .map(|(k, v)| (k, sorted(v)))
                    .collect::<Map<_, _>>(),
            )
        }
        Value::Array(a) => Value::Array(a.into_iter().map(sorted).collect()),
        v => v,
    }
}

/// The digests of `outputs` in the format `sha256sum -c` reads.
pub fn manifest(outputs: &[(&str, String)]) -> String {
    outputs
        .iter()
        .map(|(name, text)| {
            let hex: String = Sha256::digest(text.as_bytes())
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect();
            format!("{hex}  {name}\n")
        })
        .collect()
}

/// Write every file under `target/generated`, not the digests.
pub fn write_files(root: &Path) -> bool {
    let dir = root.join(DIR);
    let mut ok = fs::create_dir_all(&dir).is_ok();
    for (name, text) in &outputs(root) {
        ok &= fs::write(dir.join(name), text).is_ok();
        println!("wrote {DIR}/{name} ({} bytes)", text.len());
    }
    ok
}

/// Write every file and the committed digests.
pub fn write(root: &Path) -> bool {
    let mut ok = write_files(root);
    ok &= fs::write(root.join(MANIFEST), manifest(&outputs(root))).is_ok();
    println!("wrote {MANIFEST}");
    ok
}

/// The committed digests are those of what the catalog generates now.
pub fn check(root: &Path) -> bool {
    let want = manifest(&outputs(root));
    // A checkout may have turned the line feeds into CR LF.
    let have = fs::read_to_string(root.join(MANIFEST))
        .unwrap_or_default()
        .replace("\r\n", "\n");
    if have == want {
        println!("{MANIFEST}: up to date");
        true
    } else {
        eprintln!("{MANIFEST} is stale: run `cargo xtask guide` and commit it");
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_committed_digests_are_not_stale() {
        assert!(check(&crate::root()));
    }

    #[test]
    fn the_guide_fits_its_two_budgets() {
        let out = outputs(&crate::root());
        let size = |n: &str| out.iter().find(|o| o.0 == n).map_or(0, |o| o.1.len());
        let long = size("authoring-guide.txt");
        let short = size("authoring-guide-short.txt");
        assert!(
            long > 0 && long < views_catalog::GUIDE_BUDGET,
            "long form: {long} bytes"
        );
        assert!(
            short > 0 && short < views_catalog::SHORT_GUIDE_BUDGET,
            "short form: {short} bytes"
        );
    }

    #[test]
    fn the_schema_text_has_its_keys_in_order() {
        let v: Value = serde_json::from_str(r#"{"b": {"d": 1, "c": [{"f": 0, "e": 0}]}, "a": 2}"#)
            .unwrap_or_default();
        assert_eq!(
            serde_json::to_string(&sorted(v)).unwrap_or_default(),
            r#"{"a":2,"b":{"c":[{"e":0,"f":0}],"d":1}}"#
        );
    }

    #[test]
    fn the_manifest_names_every_file_once() {
        let out = vec![("a.txt", "x".to_string()), ("b.txt", String::new())];
        let m = manifest(&out);
        assert_eq!(m.lines().count(), 2);
        assert!(m.starts_with(
            "2d711642b726b04401627ca9fbac32f5c8530fb1903cc4db02258717921a4881  a.txt\n"
        ));
        assert!(m.ends_with(
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  b.txt\n"
        ));
    }
}
