// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! One mistake in 500 loop rows or 500 siblings is reported once, with a count, by the
//! validator and by the runtime; codes are capped apart and a flooded report stays small.

use std::rc::Rc;

use views_catalog::check;
use views_ir::{Doc, Limits, MAX_PER_CODE};
use views_runtime::{DenyAll, Frame, MemoryStore, Runtime};

fn repeated(item: &str, n: usize) -> String {
    format!(
        r#"<View version="0.1" local={{{{ n: 0, rows: [] }}}}>{}</View>"#,
        item.repeat(n)
    )
}

#[test]
fn one_mistake_in_500_siblings_is_reported_once_with_a_count() {
    let r = check(&repeated("<Txt>a</Txt>", 500));
    assert!(!r.ok);
    let listed: Vec<_> = r
        .diagnostics
        .iter()
        .filter(|d| d.code == "unknown-component")
        .collect();
    assert_eq!(listed.len(), 1, "{listed:?}");
    assert_eq!(
        listed[0].message,
        "<Txt> is not in the catalog (and 499 more like it)"
    );
    // The first place the mistake is made.
    let src = repeated("<Txt>a</Txt>", 500);
    assert_eq!(listed[0].span.unwrap().start, src.find("<Txt>").unwrap());
}

#[test]
fn one_repeated_unknown_prop_is_capped() {
    let rows: String = (0..500)
        .map(|_| "<Badge tonee=\"info\">x</Badge>")
        .collect();
    let src = format!("<View version=\"0.1\"><Col>{rows}</Col></View>");
    let r = check(&src);
    let n = r
        .diagnostics
        .iter()
        .filter(|d| d.code == "unknown-prop")
        .count();
    assert_eq!(n, 1, "{:?}", r.diagnostics);
    assert!(r.ok, "an unknown prop is a warning");
}

#[test]
fn a_mistake_inside_a_loop_is_reported_once() {
    let src = r#"<View version="0.1" local={{ rows: [1, 2, 3] }}><For each={local.rows}><Txt>{item}</Txt></For></View>"#;
    let codes: Vec<String> = check(src).diagnostics.into_iter().map(|d| d.code).collect();
    assert_eq!(codes, ["unknown-component"]);
}

#[test]
fn many_different_mistakes_of_one_code_are_summed_up() {
    let items: String = (0..60).map(|i| format!("<Tag{i} />")).collect();
    let r = check(&repeated(&items, 1));
    let listed: Vec<_> = r
        .diagnostics
        .iter()
        .filter(|d| d.code == "unknown-component")
        .collect();
    assert_eq!(listed.len(), MAX_PER_CODE);
    assert_eq!(
        listed[MAX_PER_CODE - 1].message,
        format!("and {} more like these", 60 - (MAX_PER_CODE - 1))
    );
    assert!(!r.ok);
}

#[test]
fn codes_are_capped_independently() {
    let items: String = (0..50)
        .map(|i| format!(r#"<Row class="p-[{i}px]" /><Text colr{i}="x">a</Text>"#))
        .collect();
    let r = check(&repeated(&items, 1));
    let count = |c: &str| r.diagnostics.iter().filter(|d| d.code == c).count();
    assert_eq!(count("bad-class"), MAX_PER_CODE);
    assert_eq!(count("unknown-prop"), MAX_PER_CODE);
    assert!(!r.ok);
}

#[test]
fn a_flooded_report_stays_small() {
    for src in [
        repeated("<Txt>a</Txt>", 500),
        repeated(
            &(0..500)
                .map(|i| format!(r#"<Text colr{i}="x">a</Text>"#))
                .collect::<String>(),
            1,
        ),
    ] {
        let json = serde_json::to_string(&check(&src)).expect("json");
        assert!(json.len() < 4 * 1024, "{} bytes", json.len());
    }
}

#[test]
fn one_runtime_failure_in_500_siblings_is_reported_once() {
    let src = repeated("<Text>{1 + {a: 1}}</Text>", 500);
    let doc = Doc::parse(&src, &Limits::default());
    let rt = Runtime::new(
        doc.clone(),
        Rc::new(DenyAll),
        MemoryStore::handle(),
        Limits::default(),
    );
    for id in doc.preorder() {
        for prop in doc.nodes[&id].bindings.keys() {
            rt.eval(id, prop, &Frame::root());
        }
    }
    let d = rt.diagnostics();
    assert_eq!(d.len(), 1, "{d:?}");
    assert_eq!(d[0].code, "expr-eval");
    assert!(
        d[0].message.ends_with("(and 499 more like it)"),
        "{}",
        d[0].message
    );
}
