// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! An update while a create still streams: the edits apply to the text received so far,
//! later chunks continue from the edited text, and `finish` says the stream has ended.

mod common;

use common::{edit, lim, shape, state};
use views_ir::{Artifact, Doc, EditError};

const VIEW: &str = r#"<View version="0.1" shared={{ n: 1 }}>
  <Col class="gap-2">
    <Heading>Café totals</Heading>
    <Slider name="s" min={1} max={500} />
    <Text name="t">Seats: {shared.n} of 500</Text>
  </Col>
</View>"#;

#[test]
fn an_edit_mid_stream_then_more_chunks_matches_a_fresh_parse() {
    let cut = VIEW.find("<Slider").unwrap() + 4;
    let mut a = Artifact::create("", lim());
    a.append(&VIEW[..cut]);
    a.apply_edits(&[edit("Café", "Cafe")]).unwrap();
    let after_edit = a.full_reparses();
    for c in VIEW.as_bytes()[cut..].chunks(5) {
        a.append(std::str::from_utf8(c).unwrap());
    }
    let want = VIEW.replace("Café", "Cafe");
    assert_eq!(a.source(), want);
    assert_eq!(shape(a.doc()), shape(&Doc::parse(&want, &lim())));
    assert_eq!(
        a.full_reparses(),
        after_edit,
        "later chunks re-parsed in full"
    );
}

#[test]
fn an_edit_naming_text_still_to_come_is_not_found_and_the_stream_goes_on() {
    let cut = VIEW.find("<Text").unwrap();
    let mut a = Artifact::create("", lim());
    a.append(&VIEW[..cut]);
    let before = state(&a);
    assert_eq!(
        a.apply_edits(&[edit("of 500", "of 900")]),
        Err(EditError::NotFound { index: 0 })
    );
    assert_eq!(state(&a), before);
    assert!(a.is_streaming(), "a refused edit does not end the stream");
    a.append(&VIEW[cut..]);
    a.apply_edits(&[edit("of 500", "of 900")]).unwrap();
    assert_eq!(a.source(), VIEW.replace("of 500", "of 900"));
}

#[test]
fn finish_ends_the_stream_and_changes_nothing_else() {
    let mut a = Artifact::create("", lim());
    for c in VIEW.as_bytes().chunks(7) {
        a.append(std::str::from_utf8(c).unwrap());
    }
    assert!(a.is_streaming());
    let before = state(&a);
    a.finish();
    assert!(!a.is_streaming());
    assert_eq!(state(&a), before);
    a.finish();
    assert_eq!(state(&a), before, "a second finish changes nothing");
    a.append(" ");
    assert!(a.is_streaming(), "a later chunk streams again");
}
