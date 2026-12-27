// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The safe repairs: each keeps the meaning, each is reported, and a source that needs none
//! is left alone.

use views_catalog::{ALIASES, check, component, repair};

fn notes(src: &str) -> (String, Vec<String>) {
    let r = repair(src);
    assert!(r.repairs.iter().all(|d| d.code == "repaired"));
    (r.source, r.repairs.into_iter().map(|d| d.message).collect())
}

#[test]
fn a_clean_view_is_left_alone() {
    let src = "<View version=\"0.1\"><Text>Hi</Text></View>";
    assert_eq!(notes(src), (src.to_string(), vec![]));
}

#[test]
fn the_fence_and_the_prose_around_a_view_are_removed() {
    let (s, n) = notes("```view\n<View version=\"0.1\"><Text>Hi</Text></View>\n```");
    assert_eq!(s, "<View version=\"0.1\"><Text>Hi</Text></View>\n");
    assert_eq!(n, ["the fence around the view was removed"]);
    let (s, n) = notes("Here you go:\n<View version=\"0.1\"><Text>Hi</Text></View>\nEnjoy.");
    assert_eq!(s, "<View version=\"0.1\"><Text>Hi</Text></View>\n");
    assert_eq!(n, ["the text around the view was removed"]);
}

#[test]
fn aliases_become_their_components() {
    for (from, to) in ALIASES {
        assert!(component(from).is_none(), "{from} is a component");
        assert!(component(to).is_some(), "{to} is not a component");
    }
    let (s, n) = notes("<View version=\"0.1\"><VStack><P>Hi</P></VStack></View>");
    assert_eq!(s, "<View version=\"0.1\"><Col><Text>Hi</Text></Col></View>");
    assert_eq!(n.len(), 2, "{n:?}");
    assert!(check(&s).ok);
}

#[test]
fn certain_fixes_apply_but_values_are_never_guessed() {
    let src = "<View version=\"0.1\"><Txt>Hi</Txt><Button variant=\"primry\">Go</Button></View>";
    let (s, n) = notes(src);
    assert!(s.contains("<Text>Hi</Text>"), "{s}");
    // A near option for a bad value is a guess: the author decides.
    assert!(s.contains("variant=\"primry\""), "{s}");
    assert_eq!(n.len(), 1, "{n:?}");
}

#[test]
fn an_unknown_prop_is_removed_but_an_unknown_event_is_kept() {
    let src = "<View version=\"0.1\"><Text zzqqx=\"1\" onWobble={set(local.a, 1)}>Hi</Text></View>";
    let (s, n) = notes(src);
    assert_eq!(
        s,
        "<View version=\"0.1\"><Text onWobble={set(local.a, 1)}>Hi</Text></View>"
    );
    assert_eq!(n.len(), 1, "{n:?}");
}

#[test]
fn open_tags_are_closed_and_a_cut_tag_is_dropped() {
    let (s, n) = notes("<View version=\"0.1\"><Card><Text>Hi</Text><Butt");
    assert_eq!(
        s,
        "<View version=\"0.1\"><Card><Text>Hi</Text></Card></View>\n"
    );
    assert_eq!(n.len(), 2, "{n:?}");
    assert!(check(&s).ok);
}

#[test]
fn repairing_twice_changes_nothing_more() {
    let src = "```\n<View version=\"0.1\"><HStack><Txt>a</Txt><Text foo=\"1\">b</Text>";
    let once = repair(src);
    let twice = repair(&once.source);
    assert_eq!(twice.source, once.source);
    assert!(twice.repairs.is_empty(), "{:?}", twice.repairs);
    assert!(check(&once.source).ok, "{}", once.source);
}

#[test]
fn a_template_used_before_its_define_is_not_renamed_to_a_component() {
    let src =
        "<View version=\"0.1\"><Cards /><Define name=\"Cards\"><Text>x</Text></Define></View>";
    let (s, _) = notes(src);
    assert!(s.contains("<Cards />"), "{s}");
    assert!(!s.contains("<Card />"), "{s}");
}
