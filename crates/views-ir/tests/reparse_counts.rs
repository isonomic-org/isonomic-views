// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Full re-parses counted by cause: a streaming step that fell back, an edit, a re-send.

use views_ir::{Artifact, Edit, Limits, Patch};

/// Append `src` in `step`-byte chunks (at character boundaries); the patches of each step.
fn feed(art: &mut Artifact, src: &str, step: usize) -> Vec<Vec<Patch>> {
    let mut out = Vec::new();
    let mut at = 0;
    while at < src.len() {
        let mut end = (at + step).min(src.len());
        while !src.is_char_boundary(end) {
            end += 1;
        }
        out.push(art.append(&src[at..end]));
        at = end;
    }
    out
}

/// A view whose duplicate key gives the streaming path a parser state it does not expect.
const DUP: &str = "<View><Col><Item key={x.id} key=\"dup\" /><Text>a</Text></Col></View>";

/// Given the duplicate-key view appended one byte at a time, when the host reads the
/// fallback count, then it is above zero and equals `full_reparses()`, since nothing else
/// re-parsed in full.
#[test]
fn a_fallback_is_counted_and_readable() {
    let mut art = Artifact::create("", Limits::default());
    feed(&mut art, DUP, 1);
    let n = art.fallbacks();
    assert!(n > 0);
    assert_eq!(n, art.full_reparses());
    assert_eq!(art.reparse_counts().fallbacks, n);
}

/// Given a stream with one successful edit and no unexpected parser state, when the counts
/// are read, then `full_reparses()` is 1 and the fallback count is 0: an edit is not a
/// fallback.
#[test]
fn an_edit_is_not_counted_as_a_fallback() {
    let mut art = Artifact::create("", Limits::default());
    art.append("<View><Col><Text>one</Text>");
    art.apply_edits(&[Edit::new(">one<", ">uno<")])
        .expect("edit");
    art.append("<Text>two</Text></Col></View>");
    assert_eq!(art.full_reparses(), 1);
    assert_eq!(art.fallbacks(), 0);
    assert_eq!(art.reparse_counts().edits, 1);
}

/// Given an edit that fails, when the counts are read, then nothing is counted.
#[test]
fn a_failed_edit_counts_nothing() {
    let mut art = Artifact::create("", Limits::default());
    art.append("<View><Text>one</Text>");
    assert!(art.apply_edits(&[Edit::new("absent", "x")]).is_err());
    assert_eq!(art.full_reparses(), 0);
}

/// Given a stream whose host re-sends a shorter source once, when the counts are read, then
/// the fallback count is 0 and the re-send is counted as a re-send, apart from it; a re-send
/// that only grows is an append and counts nothing.
#[test]
fn a_resend_is_counted_apart_from_fallbacks() {
    let mut art = Artifact::create("", Limits::default());
    art.append("<View><Col><Text>one</Text><Text>two</Text>");
    art.replace_source("<View><Col><Text>one</Text>".to_string());
    let c = art.reparse_counts();
    assert_eq!((c.fallbacks, c.resends, c.edits), (0, 1, 0));
    art.replace_source("<View><Col><Text>one</Text><Text>three</Text>".to_string());
    assert_eq!(art.reparse_counts(), c);
}

/// Given the duplicate-key view streamed one byte at a time and then edited, when the host
/// reads the counts, then the fallbacks are named apart from the edit and the three causes
/// add up to `full_reparses()`.
#[test]
fn the_host_can_tell_a_fallback_from_an_edit() {
    let mut art = Artifact::create("", Limits::default());
    feed(&mut art, DUP, 1);
    art.apply_edits(&[Edit::new(">a<", ">b<")]).expect("edit");
    let c = art.reparse_counts();
    assert_eq!(c.edits, 1);
    assert_eq!(c.fallbacks + c.edits + c.resends, art.full_reparses());
    assert!(c.fallbacks > 0);
}

/// Given every corpus view streamed in 1, 7 and 64-byte chunks, when the fallback count is
/// read, then it is 0 for each: the corpus has no unexpected parser state. A view with a
/// template is re-parsed in full by design and is left out.
#[test]
fn the_corpus_streams_with_no_fallback() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../corpus");
    for e in std::fs::read_dir(dir).expect("corpus") {
        let path = e.expect("entry").path();
        let src = std::fs::read_to_string(&path).unwrap_or_default();
        if src.contains("<Define") {
            continue;
        }
        for step in [1, 7, 64] {
            let mut art = Artifact::create("", Limits::default());
            feed(&mut art, &src, step);
            assert_eq!(
                art.fallbacks(),
                0,
                "{} in {step}-byte chunks",
                path.display()
            );
        }
    }
}
