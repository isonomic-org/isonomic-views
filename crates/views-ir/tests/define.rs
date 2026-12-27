// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Templates: a `Define` declares one, a use after it stands for its content with the
//! parameters put in, and streaming and edits keep the same map and IDs as a full re-parse.

use views_ir::{Artifact, Doc, Edit, Kind, Limits, NodeId};

/// The tree below the root, compact: `Tag{props}[bindings](children)`, text as `"…"`.
fn shape(doc: &Doc) -> String {
    fn walk(doc: &Doc, id: NodeId, out: &mut String) {
        let n = doc.node(id).unwrap();
        match n.kind {
            Kind::Text if n.text.trim().is_empty() => {}
            Kind::Text => out.push_str(&format!("{:?}", n.text.trim())),
            Kind::Expr => out.push_str(&format!("{{{}}}", n.bindings["value"])),
            _ => {
                out.push_str(&n.tag);
                for (k, v) in &n.props {
                    out.push_str(&format!(" {k}={v:?}"));
                }
                for (k, v) in &n.bindings {
                    out.push_str(&format!(" {k}={{{v}}}"));
                }
                if !n.children.is_empty() {
                    out.push('(');
                    for c in &n.children {
                        walk(doc, *c, out);
                        out.push(' ');
                    }
                    out.push(')');
                }
            }
        }
    }
    let mut out = String::new();
    for c in &doc.root_node().unwrap().children {
        walk(doc, *c, &mut out);
        out.push(' ');
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn codes(doc: &Doc) -> Vec<&str> {
    doc.diagnostics.iter().map(|d| d.code.as_str()).collect()
}

const METRIC: &str = r#"<View version="0.1">
<Define name="Metric" params="label value"><Stat label={label} value={value * 2} /></Define>
<Metric label="Users" value={data.users} />
<Metric label={local.name} value={3} key="b" />
</View>"#;

#[test]
fn a_use_stands_for_the_template_with_its_parameters_put_in() {
    let doc = Doc::parse(METRIC, &Limits::default());
    assert_eq!(
        shape(&doc),
        "Define name=\"Metric\" params=\"label value\" \
         Stat label={\"Users\"} value={(data.users) * 2} \
         Stat key=\"b\" label={(local.name)} value={(3) * 2}"
    );
    assert!(codes(&doc).is_empty(), "{:?}", doc.diagnostics);
}

#[test]
fn children_go_where_the_template_says_and_a_missing_parameter_is_null() {
    let src = r#"<View><Define name="Panel" params="title"><Card><Heading>{title}</Heading><Children /></Card></Define>
<Panel><Text>{title}</Text></Panel></View>"#;
    let doc = Doc::parse(src, &Limits::default());
    // The use's own children read the use's scope: their `title` is not the parameter.
    assert_eq!(
        shape(&doc),
        "Define name=\"Panel\" params=\"title\" Card(Heading({null} ) Text({title} ) )"
    );
}

#[test]
fn templates_use_templates_but_never_themselves() {
    let src = r#"<View>
<Define name="A" params="x"><B y={x} /></Define>
<Define name="B" params="y"><Text>{y}</Text></Define>
<Define name="Loop"><Loop /></Define>
<A x={1} /><Loop />
</View>"#;
    let doc = Doc::parse(src, &Limits::default());
    let s = shape(&doc);
    assert!(s.ends_with("Text({((1))} )"), "{s}");
    assert!(codes(&doc).contains(&"define-recursive"));
}

#[test]
fn a_use_before_its_define_and_a_bad_template_are_reported_or_left_alone() {
    let src = r#"<View><Metric /><Define name="Metric"><Text>m</Text></Define>
<Define name="lower"><Text /></Define><Define name="Metric"><Text /></Define>
<Metric extra="1" /><Card><Define name="Inner" /></Card></View>"#;
    let doc = Doc::parse(src, &Limits::default());
    let s = shape(&doc);
    assert!(s.starts_with("Metric Define"), "{s}");
    assert!(s.contains("Text(\"m\" ) Card(Define"), "{s}");
    let c = codes(&doc);
    assert_eq!(
        c.iter().filter(|c| **c == "define-name").count(),
        3,
        "{c:?}"
    );
    assert!(c.contains(&"define-param"));
}

#[test]
fn a_parameter_named_like_a_scope_is_reported() {
    let src = r#"<View><Define name="T" params="data"><Text /></Define></View>"#;
    let doc = Doc::parse(src, &Limits::default());
    assert_eq!(codes(&doc), ["shadowed-name"]);
}

#[test]
fn every_prefix_parses_and_streaming_gives_the_full_reparse() {
    let lim = Limits::default();
    let mut art = Artifact::create("", lim);
    let mut reference = Doc::parse("", &lim);
    for (i, _) in METRIC.char_indices().skip(1) {
        art.append(&METRIC[art.source().len()..i]);
        let (next, _) = reference.reparse(&METRIC[..i], &lim);
        assert_eq!(art.doc(), &next, "differs at byte {i}");
        reference = next;
    }
}

#[test]
fn an_unrelated_edit_keeps_the_expanded_nodes_ids() {
    let mut art = Artifact::create(METRIC, Limits::default());
    let before = art.doc().clone();
    let stat = |d: &Doc| {
        let r = d.root_node().unwrap();
        r.children
            .iter()
            .copied()
            .filter(|c| d.node(*c).unwrap().tag == "Stat")
            .collect::<Vec<_>>()
    };
    art.apply_edits(&[Edit::new("value={3}", "value={4}")])
        .unwrap();
    assert_eq!(stat(&before), stat(art.doc()));
    assert!(shape(art.doc()).contains("value={(4) * 2}"));
}

#[test]
fn a_chain_of_templates_that_doubles_itself_stops_at_the_node_budget() {
    let mut src = String::from("<View>");
    for i in 0..30 {
        src.push_str(&format!(
            "<Define name=\"T{i}\"><T{n} /><T{n} /></Define>",
            n = i + 1
        ));
    }
    src.push_str("<Define name=\"T30\"><Text>x</Text></Define><T0 /></View>");
    let lim = Limits::default();
    let started = std::time::Instant::now();
    let doc = Doc::parse(&src, &lim);
    assert!(
        started.elapsed().as_secs() < 5,
        "took {:?}",
        started.elapsed()
    );
    assert!(doc.len() <= lim.max_nodes + 1);
    assert!(codes(&doc).contains(&"limit-nodes"), "{:?}", codes(&doc));
}
