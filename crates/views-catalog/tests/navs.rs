// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! What the validator says about `Fact`, `Cite` and `Sources`.

use views_catalog::check;

fn codes(src: &str) -> Vec<String> {
    let r = check(src);
    (r.diagnostics.iter())
        .map(|d| format!("{}: {}", d.code, d.message))
        .collect()
}

const SOURCES: &str =
    r#"<Sources items={[{id: "a", title: "First"}, {id: "b", title: "Second"}]} />"#;

#[test]
fn a_view_with_citations_and_facts_validates() {
    let src = format!(
        r#"<View version="0.1"><Text>One<Cite source="a" /> and two<Cite source="b">, as said</Cite>.</Text>
  <Facts items={{[{{label: "Size", value: 3}}]}}><Fact label="Kind" value="box" /><For each={{[1, 2]}} as="n"><Fact label="Row" value={{n}} /></For></Facts>
  {SOURCES}</View>"#
    );
    assert!(codes(&src).is_empty(), "{:?}", codes(&src));
}

#[test]
fn a_fact_outside_facts_is_misplaced() {
    let c = codes(r#"<View version="0.1"><Col><Fact label="Kind" value="box" /></Col></View>"#);
    assert_eq!(c, ["misplaced: <Fact> must be inside <Facts>"]);
}

#[test]
fn a_citation_needs_a_listed_source() {
    let c = codes(&format!(
        r#"<View version="0.1"><Text>One<Cite source="z" />.</Text>{SOURCES}</View>"#
    ));
    assert_eq!(c, ["bad-value: source: 'z' is not an id in <Sources>"]);
    let c = codes(r#"<View version="0.1"><Text>One<Cite source="a" />.</Text></View>"#);
    assert_eq!(c, ["bad-value: the view has no <Sources> for this <Cite>"]);
}

#[test]
fn a_citation_is_not_inside_a_link_and_a_view_has_one_sources() {
    let c = codes(&format!(
        r#"<View version="0.1"><Text><Link to="x">One<Cite source="a" /></Link></Text>{SOURCES}{SOURCES}</View>"#
    ));
    assert_eq!(
        c,
        [
            "invalid-child: a <Cite> cannot be inside a <Link>",
            "misplaced: a view has one <Sources>; this one is not drawn"
        ]
    );
}

#[test]
fn the_nav_components_check_their_props() {
    let c = codes(
        r#"<View version="0.1" local={{ p: 1 }}><Pagination bind={local.p} /><Steps /><Tree items={[]} multiple="yes" /></View>"#,
    );
    assert!(
        c.iter()
            .any(|c| c.starts_with("missing-prop: <Pagination> needs total")),
        "{c:?}"
    );
    assert!(
        c.iter()
            .any(|c| c.starts_with("missing-prop: <Steps> needs steps")),
        "{c:?}"
    );
    assert!(c.iter().any(|c| c.starts_with("bad-value")), "{c:?}");
}
