// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

use std::rc::Rc;

use views_ir::{Doc, Limits, NodeId};
use views_runtime::{DenyAll, Frame, MemoryStore, Run, RunStyle, Runtime};

fn rt(src: &str, limits: Limits) -> Runtime {
    Runtime::new(
        Doc::parse(src, &limits),
        Rc::new(DenyAll),
        MemoryStore::handle(),
        limits,
    )
}

fn find(rt: &Runtime, tag: &str, nth: usize) -> NodeId {
    rt.doc()
        .preorder()
        .into_iter()
        .filter(|id| rt.doc().nodes[id].tag == tag)
        .nth(nth)
        .unwrap()
}

fn shape(runs: &[Run]) -> Vec<(&str, String)> {
    runs.iter()
        .map(|r| {
            let s = r.style;
            let mut flags = String::new();
            for (on, c) in [
                (s.strong, 'b'),
                (s.em, 'i'),
                (s.underline, 'u'),
                (s.strike, 's'),
                (s.mono, 'm'),
                (s.link.is_some(), 'l'),
            ] {
                if on {
                    flags.push(c);
                }
            }
            (r.text.as_str(), flags)
        })
        .collect()
}

const SRC: &str = r#"<View shared={{ due: 40, first: "Ada", last: "Lovelace" }}>
  <Text>
    Pay <Strong>${shared.due}</Strong> by <Link to="doc:terms">Friday <Em>noon</Em></Link>,
    or <Strike>later</Strike>.
  </Text>
  <Text>{shared.first} {shared.last}</Text>
  <Text><Strong>a</Strong> <Em>b</Em><Mono>c</Mono></Text>
  <Text>
    <Underline>one</Underline>
    <Strong><Em>two</Em></Strong>
    three
  </Text>
  <Text>   </Text>
  <Text>plain {shared.due}</Text>
</View>"#;

#[test]
fn inline_tags_become_styled_runs() {
    let rt = rt(SRC, Limits::default());
    let f = Frame::root();
    let link = find(&rt, "Link", 0);
    let runs = rt.runs(find(&rt, "Text", 0), &f);
    assert_eq!(
        shape(&runs),
        vec![
            ("Pay ", "".to_string()),
            ("$40", "b".into()),
            (" by ", "".into()),
            ("Friday ", "l".into()),
            ("noon", "il".into()),
            (", or ", "".into()),
            ("later", "s".into()),
            (".", "".into()),
        ]
    );
    assert_eq!(runs[3].style.link, Some(link));
    assert_eq!(
        rt.text(find(&rt, "Text", 0), &f),
        "Pay $40 by Friday noon, or later."
    );
}

#[test]
fn whitespace_between_children_separates_words() {
    let rt = rt(SRC, Limits::default());
    let f = Frame::root();
    assert_eq!(rt.text(find(&rt, "Text", 1), &f), "Ada Lovelace");
    assert_eq!(
        shape(&rt.runs(find(&rt, "Text", 2), &f)),
        vec![
            ("a", "b".to_string()),
            (" ", "".into()),
            ("b", "i".into()),
            ("c", "m".into())
        ]
    );
    assert_eq!(rt.text(find(&rt, "Text", 3), &f), "one two three");
    assert_eq!(
        shape(&rt.runs(find(&rt, "Text", 3), &f)),
        vec![
            ("one", "u".to_string()),
            (" ", "".into()),
            ("two", "bi".into()),
            (" three", "".into())
        ]
    );
}

#[test]
fn runs_are_trimmed_merged_and_bounded() {
    let r = rt(SRC, Limits::default());
    let f = Frame::root();
    assert!(r.runs(find(&r, "Text", 4), &f).is_empty());
    let plain: Vec<(String, RunStyle)> = r
        .runs(find(&r, "Text", 5), &f)
        .into_iter()
        .map(|x| (x.text, x.style))
        .collect();
    assert_eq!(plain, [("plain 40".to_string(), RunStyle::default())]);
    let tight = Limits::default().with_max_text(6);
    // The document is parsed with the default limits; only the runtime's bound is tight.
    let r = Runtime::new(
        Doc::parse(SRC, &Limits::default()),
        Rc::new(DenyAll),
        MemoryStore::handle(),
        tight,
    );
    assert_eq!(r.text(find(&r, "Text", 0), &f), "Pay $4");
    assert_eq!(r.runs(find(&r, "Text", 0), &f).len(), 2);
}
