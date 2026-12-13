// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The list of diagnostic codes is stable and published: every code the parser, the builder,
//! the validator and the runtime emit is in `CODES`, every listed code is emitted somewhere,
//! and the specification and the authoring guide list them all.

use std::path::Path;
use std::rc::Rc;

use views_catalog::{authoring_guide, check};
use views_ir::{CODES, Diagnostic, Doc, Limits, is_code};
use views_runtime::{DenyAll, Frame, MemoryStore, Runtime};

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");

/// Crates whose code reports diagnostics.
const ENGINE: &[&str] = &["views-markup", "views-ir", "views-catalog", "views-runtime"];

/// Views that between them trip the parser, the limits, the validator and the runtime.
const BROKEN: &[&str] = &[
    r#"<View version="0.1">
  <Col>
    <Slider maxx={1000} min=1 />
    <Frobnicate />
    <Text>{nosuch(1)} é {local.</Text>
    <Button onClick={explode()}>Go</Button>
    <Image src="https://example.invalid/x.png" />
  </Col>
"#,
    "",
    "<Col></Col>",
    r#"<View version="9"><View /></View>"#,
    r#"<View><Col>loose <Em>x</Em></Col><Text><Col /></Text></View>trailing<Col />"#,
    r#"<View version="0.1"><Else>x</Else><Tab label="a" /><Image asset="cover" /></View>"#,
    r#"<View version="0.1" local={{ n: 0 }}><Row class="p-[3px]" /><Badge tone="loud">x</Badge>
<Slider value={1} bind={data.x} onChange={nope(1)} /><Text>{x + 1}{}</Text>
<Text class={local.n}>a</Text><Image asset="../a.png" alt="a" /></View>"#,
    r#"<View version="0.1" a="1" a="2" b=c><Text>a < b</Text></Col><Text>{(1]}</Text>~</View>"#,
    r#"<View version="0.1"><Text>{1 + {a: 1}}</Text><Text>{undefinedFn()}</Text></View>"#,
];

fn corpus() -> Vec<String> {
    let mut out: Vec<String> = std::fs::read_dir(format!("{ROOT}/corpus"))
        .expect("corpus directory")
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "view"))
        .map(|p| std::fs::read_to_string(&p).unwrap_or_default())
        .collect();
    out.sort();
    out
}

/// The runtime's diagnostics after evaluating every binding of every node, asking for every
/// image and slot, and listing every loop, all from the root frame and with nothing granted.
fn runtime_diagnostics(src: &str) -> Vec<Diagnostic> {
    let doc = Doc::parse(src, &Limits::default());
    let rt = Runtime::new(
        doc.clone(),
        Rc::new(DenyAll),
        MemoryStore::handle(),
        Limits::default(),
    );
    let root = Frame::root();
    for id in doc.preorder() {
        let n = &doc.nodes[&id];
        for prop in n.bindings.keys().filter(|p| !p.starts_with("on")) {
            rt.eval(id, prop, &root);
        }
        match n.tag.as_str() {
            "Image" | "Avatar" => {
                let _ = rt.image(id, "asset", &root);
            }
            "Slot" => {
                let _ = rt.slot(id, &root);
            }
            "For" => {
                rt.for_items(id, &root);
            }
            _ => {}
        }
    }
    rt.diagnostics()
}

/// Files under `dir`, recursively.
fn rust_files(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let p = e.path();
        if p.is_dir() {
            rust_files(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

/// Engine source with unit-test modules cut off: everything from a top-level
/// `#[cfg(test)]` line that is followed by a `mod` line.
fn engine_sources() -> Vec<(String, String)> {
    let mut files = Vec::new();
    for c in ENGINE {
        rust_files(Path::new(&format!("{ROOT}/crates/{c}/src")), &mut files);
    }
    files.sort();
    files
        .into_iter()
        .map(|p| {
            let s = std::fs::read_to_string(&p).unwrap_or_default();
            let lines: Vec<&str> = s.lines().collect();
            let end = (0..lines.len())
                .find(|&i| {
                    lines[i] == "#[cfg(test)]"
                        && lines.get(i + 1).is_some_and(|l| l.starts_with("mod "))
                })
                .unwrap_or(lines.len());
            let p = p.display().to_string().replace('\\', "/");
            (p, lines[..end].join("\n"))
        })
        .collect()
}

/// Constructors whose first argument is the code.
const OPENERS: &[&str] = &["Diagnostic::new(", "self.diag(", "code: "];

/// The first argument of each constructor call in the source: `Ok` for a code literal, `Err`
/// for anything else (a variable).
fn first_arguments(src: &str) -> Vec<Result<String, String>> {
    let mut out = Vec::new();
    for opener in OPENERS {
        for (at, _) in src.match_indices(opener) {
            let rest = src[at + opener.len()..].trim_start();
            match rest.strip_prefix('"') {
                Some(lit) => out.push(Ok(lit[..lit.find('"').unwrap_or(0)].to_string())),
                // A `code:` field is only read when it is a literal: the text also holds
                // records such as `{code: event}` in examples.
                None if *opener == "code: " => {}
                None => {
                    let end = rest.find([',', ')', '\n']).unwrap_or(rest.len());
                    out.push(Err(rest[..end].trim().to_string()));
                }
            }
        }
    }
    out
}

/// The places a code reaches a constructor through a variable: the file, the variable, and
/// the codes it may hold (each written as a literal in that file). The builder's `d.code` is
/// the parser's own code, which its `self.diag(` calls give as literals.
const THROUGH_VARIABLES: &[(&str, &str, &[&str])] = &[
    (
        "views-catalog/src/validate/names.rs",
        "code",
        &["unknown-name", "unknown-function"],
    ),
    (
        "views-runtime/src/image.rs",
        "code",
        &["url-not-allowed", "limit-image", "host-denied"],
    ),
    ("views-ir/src/build.rs", "d.code", &[]),
    (
        "views-runtime/src/actions.rs",
        "code",
        &["limit-state", "limit-rate", "action"],
    ),
    (
        "views-runtime/src/request.rs",
        "code",
        &["limit-state", "action"],
    ),
];

/// Every code a constructor in the engine is given: the literals, and what the variables in
/// [`THROUGH_VARIABLES`] hold.
fn used_codes() -> Vec<(String, String)> {
    let mut out = Vec::new();
    for (file, src) in engine_sources() {
        for arg in first_arguments(&src) {
            match arg {
                Ok(code) => out.push((file.clone(), code)),
                Err(var) => {
                    let Some((_, _, codes)) = THROUGH_VARIABLES
                        .iter()
                        .find(|(f, v, _)| file.ends_with(f) && *v == var)
                    else {
                        panic!("{file}: a code passed as `{var}`; add it to THROUGH_VARIABLES");
                    };
                    for code in *codes {
                        assert!(src.contains(&format!("\"{code}\"")), "{file}: {code}");
                        out.push((file.clone(), code.to_string()));
                    }
                }
            }
        }
    }
    out
}

#[test]
fn every_code_written_in_the_engine_is_listed() {
    let used = used_codes();
    assert!(used.len() > 40, "only {} codes found", used.len());
    for (file, code) in &used {
        assert!(is_code(code), "{file}: `{code}` is not in CODES");
    }
}

#[test]
fn every_variable_site_is_still_there() {
    let sources = engine_sources();
    for (file, var, _) in THROUGH_VARIABLES {
        let (_, src) = sources
            .iter()
            .find(|(f, _)| f.ends_with(file))
            .unwrap_or_else(|| panic!("{file} is gone"));
        assert!(
            first_arguments(src).contains(&Err(var.to_string())),
            "{file} no longer passes `{var}`"
        );
    }
}

#[test]
fn every_listed_code_is_given_to_a_constructor() {
    let used: std::collections::BTreeSet<String> =
        used_codes().into_iter().map(|(_, c)| c).collect();
    for (code, _) in CODES {
        assert!(
            used.contains(*code),
            "`{code}` is listed but no constructor is given it"
        );
    }
}

#[test]
fn every_code_the_validator_emits_is_listed() {
    let mut srcs: Vec<String> = BROKEN.iter().map(|s| s.to_string()).collect();
    for src in corpus() {
        // Every cut at a tenth of the view, and the view without its version.
        for k in 1..10 {
            let mut cut = src.len() * k / 10;
            while !src.is_char_boundary(cut) {
                cut -= 1;
            }
            srcs.push(src[..cut].to_string());
        }
        srcs.push(src.replacen(r#" version="0.1""#, "", 1));
    }
    let mut seen = std::collections::BTreeSet::new();
    for src in &srcs {
        for d in check(src).diagnostics {
            assert!(is_code(&d.code), "unlisted code {d:?}");
            seen.insert(d.code);
        }
    }
    assert!(seen.len() >= 25, "only {seen:?}");
}

#[test]
fn every_code_the_runtime_emits_is_listed() {
    let mut seen = std::collections::BTreeSet::new();
    for src in BROKEN.iter().map(|s| s.to_string()).chain(corpus()) {
        for d in runtime_diagnostics(&src) {
            assert!(is_code(&d.code), "unlisted code {d:?}");
            seen.insert(d.code);
        }
    }
    for code in ["expr-eval", "host-denied", "url-not-allowed"] {
        assert!(seen.contains(code), "{code} not reached: {seen:?}");
    }
}

#[test]
fn the_guide_lists_every_code_with_its_meaning() {
    let guide = authoring_guide(&[]);
    let at = guide
        .find("DIAGNOSTIC CODES")
        .expect("a section for the codes");
    let section = &guide[at..];
    for (code, meaning) in CODES {
        let line = section
            .lines()
            .find(|l| l.trim_start().starts_with(&format!("`{code}` ")))
            .unwrap_or_else(|| panic!("`{code}` is not in the guide"));
        assert!(line.ends_with(meaning), "{line}");
    }
    assert!(section.contains("more like it"));
}

#[test]
fn the_specification_lists_every_code() {
    let spec = std::fs::read_to_string(format!("{ROOT}/docs/spec/ir.md")).expect("spec page");
    for (code, meaning) in CODES {
        assert!(
            spec.contains(&format!("| `{code}` | {meaning} |")),
            "`{code}` is not in the table of codes"
        );
    }
}

#[test]
fn the_guide_sends_maps_players_and_embeds_to_slot() {
    let g = authoring_guide(&[]).to_lowercase();
    let at = g.find("\n<slot>").expect("a Slot entry");
    let entry = &g[at..(at + 600).min(g.len())];
    for word in ["map", "player", "embed", "no tag"] {
        assert!(entry.contains(word), "the Slot entry does not say {word}");
    }
}
