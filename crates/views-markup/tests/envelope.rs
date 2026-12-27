// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Views inside a message of prose: found while it streams, with nothing of the prose in a
//! view, nothing of a view in the prose, and the fence around a view stripped.

use views_markup::{Envelope, Piece, split_message, views_in};

const MESSAGE: &str = "Here is the plan.\n\n```view\n<View version=\"0.1\">\n  <Text>One</Text>\n</View>\n```\n\nAnd a second one:\n<View><Text>Two</Text></View> done.\n\n```xml\n<Not>a view</Not>\n```\n\n````md\n```view\n<View><Text>quoted</Text></View>\n```\n````\nEnd.";

fn prose(pieces: &[Piece]) -> String {
    (pieces.iter())
        .filter_map(|p| match p {
            Piece::Prose(s) => Some(s.as_str()),
            _ => None,
        })
        .collect()
}

#[test]
fn views_and_prose_come_apart() {
    let views = views_in(MESSAGE);
    assert_eq!(
        views,
        [
            "<View version=\"0.1\">\n  <Text>One</Text>\n</View>\n",
            "<View><Text>Two</Text></View>",
        ]
    );
    let p = prose(&split_message(MESSAGE));
    assert!(
        p.starts_with("Here is the plan.\n\n\nAnd a second one:\n done."),
        "{p}"
    );
    assert!(p.contains("```xml\n<Not>a view</Not>\n```"), "{p}");
    // A view quoted inside another code block stays prose.
    assert!(
        p.contains("```view\n<View><Text>quoted</Text></View>\n```\n````\nEnd."),
        "{p}"
    );
    assert!(!p.contains("One") && !p.contains("Two"));
}

#[test]
fn a_fence_with_another_mark_around_a_view_is_stripped() {
    let m = "Sure:\n```xml\n\n<View><Text>Hi</Text></View>\n```\nThanks";
    assert_eq!(views_in(m), ["<View><Text>Hi</Text></View>\n"]);
    assert_eq!(prose(&split_message(m)), "Sure:\nThanks");
}

#[test]
fn a_view_never_closed_ends_with_the_message() {
    let pieces = split_message("Look:\n```view\n<View><Text>Half");
    assert_eq!(
        pieces,
        [
            Piece::Prose("Look:\n".into()),
            Piece::Open,
            Piece::View("<View><Text>Half".into()),
            Piece::Close { closed: false },
        ]
    );
}

#[test]
fn any_chunking_gives_the_same_pieces_and_never_leaks() {
    let whole = split_message(MESSAGE);
    for size in [1, 2, 3, 5, 7, 11, 64] {
        let mut e = Envelope::new();
        let mut got = Vec::new();
        let bytes: Vec<char> = MESSAGE.chars().collect();
        for chunk in bytes.chunks(size) {
            got.extend(e.push(&chunk.iter().collect::<String>()));
        }
        got.extend(e.finish());
        // Pieces may be cut differently; joined they are the same.
        assert_eq!(join(got), join(whole.clone()), "chunks of {size}");
    }
}

fn join(pieces: Vec<Piece>) -> Vec<Piece> {
    let mut out: Vec<Piece> = Vec::new();
    for p in pieces {
        match (out.last_mut(), p) {
            (Some(Piece::Prose(a)), Piece::Prose(b)) | (Some(Piece::View(a)), Piece::View(b)) => {
                a.push_str(&b)
            }
            (_, p) => out.push(p),
        }
    }
    out
}

#[test]
fn prose_streams_without_waiting_for_the_line_to_end() {
    let mut e = Envelope::new();
    assert_eq!(e.push("Hello th"), [Piece::Prose("Hello th".into())]);
    // A line start that could open a view waits.
    assert_eq!(e.push("ere\n<Vi"), [Piece::Prose("ere\n".into())]);
    assert_eq!(
        e.push("ew><Text>A</Te"),
        [Piece::Open, Piece::View("<View><Text>A</Te".into())]
    );
    assert!(e.in_view());
    // The start of `</View>` waits.
    assert_eq!(e.push("xt></Vi"), [Piece::View("xt>".into())]);
    assert_eq!(
        e.push("ew>!"),
        [
            Piece::View("</View>".into()),
            Piece::Close { closed: true },
            Piece::Prose("!".into())
        ]
    );
}

#[test]
fn a_bare_view_that_closes_itself_ends_at_its_tag() {
    let m = "Here:\n<View title=\"a > b\" when={x > 1} />\nThat's all.\n";
    let whole = split_message(m);
    assert_eq!(views_in(m), ["<View title=\"a > b\" when={x > 1} />"]);
    assert_eq!(prose(&whole), "Here:\n\nThat's all.\n");
    for size in [1, 2, 3, 5, 7] {
        let mut e = Envelope::new();
        let mut got = Vec::new();
        let chars: Vec<char> = m.chars().collect();
        for chunk in chars.chunks(size) {
            got.extend(e.push(&chunk.iter().collect::<String>()));
        }
        got.extend(e.finish());
        assert_eq!(join(got), join(whole.clone()), "chunks of {size}");
    }
    // At the very end of a message too.
    assert_eq!(
        split_message("Done:\n<View />").last(),
        Some(&Piece::Close { closed: true })
    );
}
