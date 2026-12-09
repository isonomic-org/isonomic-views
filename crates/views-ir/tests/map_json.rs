// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The node map as JSON: the pinned shape, the round
//! trip of every corpus map and prefix, defaults on read, and a map whose keys disagree with
//! its IDs.

use views_ir::{Doc, Limits};

fn lim() -> Limits {
    Limits::default()
}

fn corpus() -> Vec<(String, String)> {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../corpus");
    let mut out: Vec<(String, String)> = std::fs::read_dir(dir)
        .expect("corpus directory")
        .filter_map(|e| {
            let p = e.ok()?.path();
            if p.extension()? != "view" {
                return None;
            }
            let name = p.file_name()?.to_string_lossy().into_owned();
            Some((name, std::fs::read_to_string(&p).ok()?))
        })
        .collect();
    out.sort();
    out
}

/// Given `<View><Text>a</Text></View>`, when it is written as JSON, then the text
/// equals the pinned string: string keys in order, snake-case kinds, `parent: null` on the
/// root, no empty fields.
#[test]
fn the_json_shape_names_kinds_in_snake_case_and_omits_empty_fields() {
    let d = Doc::parse("<View><Text>a</Text></View>", &lim());
    let want = concat!(
        r#"{"root":1,"nodes":{"#,
        r#""1":{"id":1,"kind":"element","tag":"View","children":[2],"parent":null,"#,
        r#""span":{"start":0,"end":27},"complete":true},"#,
        r#""2":{"id":2,"kind":"element","tag":"Text","children":[3],"parent":1,"#,
        r#""span":{"start":6,"end":20},"complete":true},"#,
        r##""3":{"id":3,"kind":"text","tag":"#text","text":"a","parent":2,"##,
        r#""span":{"start":12,"end":13},"complete":true}},"#,
        r#""next_id":4}"#
    );
    assert_eq!(d.to_json(), want);
}

/// Given a map written as JSON and read back, when both the original and the
/// copy are re-parsed with the same edit, then the two results and their patches are equal.
#[test]
fn a_map_read_back_from_json_continues_with_the_same_ids_and_patches() {
    let src =
        r#"<View><Col><Text>a {x}</Text><Card key="k">c</Card><Slider min={1} /></Col></View>"#;
    let a = Doc::parse(src, &lim());
    let b = Doc::from_json(&a.to_json()).unwrap();
    let edited = src.replace("<Text>a", "<Badge>n</Badge><Text>a2");
    let (ra, pa) = a.reparse(&edited, &lim());
    let (rb, pb) = b.reparse(&edited, &lim());
    assert_eq!(ra, rb);
    assert_eq!(pa, pb);
    assert!(!pa.is_empty());
}

/// Given a node's JSON without `props`, `text` and `children`, it reads back with
/// them empty; given one without `complete`, then `from_json` returns an error naming
/// `complete`.
#[test]
fn json_without_optional_fields_reads_and_json_without_complete_is_refused() {
    let ok = r#"{"root":1,"nodes":{"1":{"id":1,"kind":"element","tag":"View","parent":null,"span":{"start":0,"end":8},"complete":true}},"next_id":2}"#;
    let d = Doc::from_json(ok).unwrap();
    let r = d.root_node().unwrap();
    assert!(r.props.is_empty() && r.bindings.is_empty() && r.text.is_empty());
    assert!(r.children.is_empty() && d.diagnostics.is_empty());
    let bad = ok.replace(r#","complete":true"#, "");
    let err = Doc::from_json(&bad).unwrap_err();
    assert!(err.contains("complete"), "{err}");
}

/// Given JSON whose key `"5"` holds a node with `id` 3, when it is read, then
/// `from_json` refuses it.
#[test]
fn json_whose_map_key_disagrees_with_the_node_id_is_refused() {
    let j = r#"{"root":5,"nodes":{"5":{"id":3,"kind":"element","tag":"View","parent":null,"span":{"start":0,"end":8},"complete":true}},"next_id":6}"#;
    assert!(
        Doc::from_json(j).is_err(),
        "key 5 holding node 3 is accepted"
    );
}

/// Given text with quotes, backslashes, control characters and emoji inside
/// props, bindings and text, when the map round trips, then every value is equal.
#[test]
fn awkward_text_survives_the_round_trip() {
    let src = "<View title=\"say \\ &quot;hi&quot; \u{1F600}\" when={a == \"x\\\\y\"}><Text>tab\u{1}\u{7f} \u{2028} é \u{1F44D}</Text></View>";
    let mut d = Doc::parse(src, &lim());
    let root = d.root.unwrap();
    let n = d.nodes.get_mut(&root).unwrap();
    n.props
        .insert("raw".into(), "\"\\\n\t\u{0}\u{1b}\u{FFFF}".into());
    n.bindings.insert("k\"ey".into(), "{\"a\":1}".into());
    let back = Doc::from_json(&d.to_json()).unwrap();
    assert_eq!(back, d);
    let text = back
        .nodes
        .values()
        .find(|n| n.text.contains("tab"))
        .unwrap();
    assert!(text.text.contains('\u{1F44D}') && text.text.contains('\u{1}'));
}

/// Given every corpus view and ten prefixes of each, when each map is written,
/// read back and written again, then the map is equal and the two texts are equal byte for
/// byte.
#[test]
fn every_corpus_view_and_prefix_survives_json_byte_for_byte() {
    let mut maps = 0;
    for (name, src) in corpus() {
        for k in 1..=10 {
            let mut end = src.len() * k / 10;
            while !src.is_char_boundary(end) {
                end += 1;
            }
            let d = Doc::parse(&src[..end], &lim());
            let j = d.to_json();
            let back = Doc::from_json(&j).unwrap_or_else(|e| panic!("{name} at {end}: {e}"));
            assert_eq!(back, d, "{name} at {end}");
            assert_eq!(back.to_json(), j, "{name} at {end}");
            maps += 1;
        }
    }
    assert!(maps > 500, "{maps}");
}

/// Given a map at the 2,000-node limit, when it is written and read back, then it is equal.
#[test]
fn a_map_at_the_node_limit_round_trips_through_json() {
    let rows: String = (0..666)
        .map(|i| format!("<Row n=\"{i}\"><Text>row {i} {{x}}</Text></Row>"))
        .collect();
    let d = Doc::parse(&format!("<View>{rows}<Divider /></View>"), &lim());
    assert!(d.len() >= 1_990, "{}", d.len());
    let j = d.to_json();
    let back = Doc::from_json(&j).unwrap();
    assert_eq!(back, d);
}

/// Given JSON whose root, parent or child names no node, or whose child points to another
/// parent, when it is read, then `from_json` refuses it.
#[test]
fn json_with_broken_links_is_refused() {
    let node = |id: u32, parent: &str, kids: &str| {
        format!(
            r#""{id}":{{"id":{id},"kind":"element","tag":"View","parent":{parent},"children":[{kids}],"span":{{"start":0,"end":1}},"complete":true}}"#
        )
    };
    let cases = [
        format!(
            r#"{{"root":9,"nodes":{{{}}},"next_id":2}}"#,
            node(1, "null", "")
        ),
        format!(
            r#"{{"root":1,"nodes":{{{},{}}},"next_id":3}}"#,
            node(1, "null", ""),
            node(2, "7", "")
        ),
        format!(
            r#"{{"root":1,"nodes":{{{}}},"next_id":3}}"#,
            node(1, "null", "2")
        ),
        format!(
            r#"{{"root":1,"nodes":{{{},{},{}}},"next_id":4}}"#,
            node(1, "null", "2"),
            node(2, "3", ""),
            node(3, "1", "")
        ),
    ];
    for j in &cases {
        assert!(Doc::from_json(j).is_err(), "{j}");
    }
    let ok = format!(
        r#"{{"root":1,"nodes":{{{},{}}},"next_id":3}}"#,
        node(1, "null", "2"),
        node(2, "1", "")
    );
    assert!(Doc::from_json(&ok).is_ok(), "{ok}");
}
