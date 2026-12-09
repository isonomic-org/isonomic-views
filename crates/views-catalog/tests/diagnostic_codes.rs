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

/// Engine source with unit tests cut off.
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
            let s = s
                .split("#[cfg(test)]\nmod tests")
                .next()
                .unwrap_or_default()
                .to_string();
            (p.display().to_string(), s)
        })
        .collect()
}

/// Code literals in the source: the first argument of `Diagnostic::new(` and of the parser's
/// `diag(`, and the value of a `code:` field.
fn literal_codes(src: &str) -> Vec<String> {
    let mut out = Vec::new();
    for opener in ["Diagnostic::new(", "self.diag(", "code: "] {
        for (at, _) in src.match_indices(opener) {
            let rest = src[at + opener.len()..].trim_start();
            if let Some(lit) = rest.strip_prefix('"')
                && let Some(end) = lit.find('"')
            {
                out.push(lit[..end].to_string());
            }
        }
    }
    out
}

#[test]
fn every_code_written_in_the_engine_is_listed() {
    let sources = engine_sources();
    assert!(sources.len() > 20, "{} files", sources.len());
    let mut found = 0;
    for (file, src) in &sources {
        for code in literal_codes(src) {
            found += 1;
            assert!(is_code(&code), "{file}: `{code}` is not in CODES");
        }
    }
    assert!(found > 40, "only {found} code literals found");
}

#[test]
fn every_listed_code_is_written_in_the_engine() {
    // The list itself does not count.
    let all: String = engine_sources()
        .into_iter()
        .filter(|(f, _)| !f.ends_with("views-ir/src/codes.rs"))
        .map(|(_, s)| s)
        .collect();
    for (code, _) in CODES {
        assert!(
            all.contains(&format!("\"{code}\"")),
            "`{code}` is listed but nothing reports it"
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
