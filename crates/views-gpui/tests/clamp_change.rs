// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Clamped text through change: the last cut line reaches the edge, text that fits gets no
//! link, a column resized across the cut, words streaming in, a link past the cut, and a
//! clamp in each row of a `For`.
//!
//! Like `select.rs`, this file has its own `main`: the UI platform must be created on the
//! main thread.

mod clamp_support;

use clamp_support::{Shown, WIDTH, run};
use ui::{point, px};
use views_expr::Value;
use views_runtime::Frame;

const LONG: &str = "The quick brown fox jumps over the lazy dog, and then it does it again, and \
                    again, because a clamp needs more text than two lines can hold, so this \
                    sentence keeps going well past the edge of the window and round onto a \
                    third and a fourth line, and then a fifth for good measure.";

/// Fits one line of the window, not one line of a `w-48` column.
const MID: &str = "A short sentence that fits one wide line but not one narrow line.";

/// Given the same long text with `lines={2}` and without it, in the same
/// width, when both are drawn, then the cut text's second line, without its ellipsis, is the
/// start of the uncut text's second line and is at most three characters shorter: the last
/// line ends at the edge, not a word or more before it.
fn the_last_cut_line_reaches_the_edge() {
    let mut s = Shown::with(&format!(
        r#"<View version="0.1">
  <Text lines={{2}}>{LONG}</Text>
  <Text>END</Text>
  <Text>{LONG}</Text>
  <Text>END</Text>
</View>"#
    ));
    let b = s.blocks(2., 2);
    let cut = b[0][1].trim_end_matches('…');
    let whole = &b[1][1];
    assert!(whole.starts_with(cut), "{cut:?} / {whole:?}");
    let short = whole.chars().count() - cut.chars().count();
    assert!(short <= 3, "the last line ends {short} characters early");
}

/// Given an `expandable` text with `lines={2}` that streams in word by word,
/// when each word lands, then there is no link while the words fit two lines, and the link
/// is there from the first word that does not fit: the cut is measured again on every
/// change of the content.
fn the_link_appears_when_streamed_words_stop_fitting() {
    let mut s = Shown::with("<View version=\"0.1\">\n  <Text lines={2} expandable>");
    let text = s.node("Text", 0);
    let more = s.more(text, &views_runtime::Frame::root());
    let mut seen = Vec::new();
    for word in LONG.split(' ') {
        s.append(&format!("{word} "));
        seen.push(s.shows(more.clone()));
    }
    let first = seen.iter().position(|on| *on).expect("the link appeared");
    assert!(first > 10, "the link came at word {first}");
    assert!(seen[first..].iter().all(|on| *on), "{seen:?}");
}

/// Given three `expandable` texts with `lines={2}`: one longer than two
/// lines, one short, and one that is exactly the first two drawn lines of the long one,
/// when the view is drawn, then only the first is counted as cut and only it has a link.
fn the_link_shows_only_under_text_that_was_cut() {
    let mut whole = Shown::with(&format!(
        r#"<View version="0.1"><Text>{LONG}</Text><Text>END</Text></View>"#
    ));
    let lines = whole.blocks(2., 1).remove(0);
    let exact = format!("{}{}", lines[0], lines[1]);
    let mut s = Shown::with(&format!(
        r#"<View version="0.1">
  <Text lines={{2}} expandable>{LONG}</Text>
  <Text lines={{2}} expandable>Short.</Text>
  <Text lines={{2}} expandable>{exact}</Text>
</View>"#
    ));
    assert_eq!(s.counts(), (1, 0), "only the long text is cut");
    let shown: Vec<bool> = (0..3)
        .map(|i| {
            let t = s.node("Text", i);
            let more = s.more(t, &Frame::root());
            s.shows(more)
        })
        .collect();
    assert_eq!(shown, [true, false, false]);
}

/// Given a closed `expandable` text in a `w-48` column, when the column is
/// edited to `w-full` and back, then the link goes when the text fits and returns when it is
/// cut again; and a text opened while narrow keeps its "Show less" link when widened.
fn the_link_comes_and_goes_as_the_column_widens_and_narrows() {
    let at = |class: &str| {
        format!(
            r#"<View version="0.1"><Row class="{class}"><Text lines={{1}} expandable>{MID}</Text></Row></View>"#
        )
    };
    let mut s = Shown::with(&at("w-48"));
    let t = s.node("Text", 0);
    let more = s.more(t, &Frame::root());
    assert!(s.shows(more.clone()) && s.counts() == (1, 0));
    s.set_source(&at("w-full"));
    assert!(!s.shows(more.clone()), "the text fits: no link");
    assert_eq!(s.counts(), (0, 0));
    s.set_source(&at("w-48"));
    assert!(s.shows(more.clone()), "cut again: the link is back");
    s.click(more.clone());
    s.set_source(&at("w-full"));
    assert_eq!(s.counts().1, 1, "open is kept while it fits");
    assert!(s.shows(more), "and its Show less link is drawn");
}

const HIDDEN: &str = r#"<Text lines={1}>LONG <Link onClick={set(local.hidden, local.hidden + 1)}>the hidden terms</Link></Text>"#;

const SEEN: &str = r#"<Text lines={1}>Read <Link onClick={set(local.seen, local.seen + 1)}>the terms that start early and run on LONG</Link></Text>"#;

fn linked_view(texts: &[&str]) -> Shown {
    let body: Vec<String> = texts
        .iter()
        .map(|t| format!("  {}\n  <Text>END</Text>", t.replace("LONG", LONG)))
        .collect();
    Shown::with(&format!(
        "<View version=\"0.1\" local={{{{ hidden: 0, seen: 0 }}}}>\n{}\n</View>",
        body.join("\n")
    ))
}

/// The heights at which the text before the `nth` `END` is drawn, every 5 pixels.
fn heights(s: &mut Shown, nth: usize) -> Vec<f32> {
    let (mut out, mut ends, mut last) = (Vec::new(), 0, String::new());
    let mut y = 2.;
    while ends <= nth && y < 300. {
        let line = s.drag(point(px(2.), px(y)), point(px(WIDTH - 2.), px(y)));
        if line == "END" {
            if last != "END" {
                ends += 1;
            }
        } else if !line.is_empty() && ends == nth {
            out.push(y);
        }
        last = line;
        y += 5.;
    }
    out
}

/// Press every 12 pixels along the line at `y` until `path` changes; whether it did.
fn press_along(s: &mut Shown, y: f32, path: &str) -> bool {
    for x in (4..(WIDTH as i32 - 4)).step_by(12) {
        s.tap(point(px(x as f32), px(y)));
        if s.get(&["local", path]) != Value::Num(0.0) {
            return true;
        }
    }
    false
}

/// Given a one-line clamp whose link lies wholly past the cut, and, in a
/// view of its own, one whose link starts before the cut, when the pointer presses every 12
/// pixels along the drawn line, then the hidden link is never hovered or followed, and the
/// visible part of the other is followed.
fn a_link_past_the_cut_cannot_be_reached() {
    let mut s = linked_view(&[HIDDEN]);
    for y in heights(&mut s, 0) {
        for x in (4..(WIDTH as i32 - 4)).step_by(12) {
            s.tap(point(px(x as f32), px(y)));
            assert!(s.hovered_link().is_none(), "hovered at {x}, {y}");
        }
    }
    assert_eq!(s.get(&["local", "hidden"]), Value::Num(0.0));
    let mut s = linked_view(&[SEEN]);
    let ys = heights(&mut s, 0);
    assert!(
        press_along(&mut s, ys[ys.len() / 2], "seen"),
        "the visible part of the link was never followed"
    );
}

/// Given the two clamped texts of P3b in one view, when the pointer presses
/// along the second one's line, then its visible link is followed, as it is when the text
/// stands alone: another paragraph with a link does not swallow the press.
fn a_visible_link_in_a_clamp_is_followed_beside_another_linked_text() {
    let mut s = linked_view(&[HIDDEN, SEEN]);
    let ys = heights(&mut s, 1);
    assert!(
        press_along(&mut s, ys[ys.len() / 2], "seen"),
        "the press on the visible link was lost"
    );
}

/// Given three `expandable` rows of a `For`, when row 1 is opened, then three
/// are counted as cut and one as open, and only row 1 is drawn whole.
fn each_row_of_a_for_opens_on_its_own() {
    let mut s = Shown::with(&format!(
        r#"<View version="0.1" local={{{{ rows: ["a", "b", "c"] }}}}>
  <For each={{local.rows}}><Text lines={{1}} expandable>{{item}} {LONG}</Text></For>
</View>"#
    ));
    assert_eq!(s.counts(), (3, 0));
    let f = s.node("For", 0);
    let t = s.node("Text", 0);
    let rows = s.items(f);
    let links: Vec<_> = rows.iter().map(|r| s.more(t, r)).collect();
    s.click(links[1].clone());
    assert_eq!(s.counts(), (3, 1));
    let all = s.select_all();
    assert_eq!(all.matches("good measure.").count(), 1, "{all:?}");
    let open = all.find("good measure.").expect("the open row");
    assert!(all[..open].contains("b The quick") && all[open..].contains("c The quick"));
}

/// Given a view with every kind of clamp, when it is streamed one character at
/// a time with a frame after each, then no frame panics and the final counts are those of the
/// whole view.
fn every_prefix_of_a_clamped_view_draws() {
    let src = r#"<View version="0.1" local={{ n: 2, rows: ["a", "b"] }}>
  <Heading lines={1}>A heading long enough to be cut on one line of a narrow column, it goes on</Heading>
  <Row class="w-48"><Text lines={local.n} expandable more="Más" less="Menos">Żółć gęślą jaźń 日本語のテキストは長いです、とても長いです and more and more, and then it goes on and on for a good many words past any two lines</Text></Row>
  <Col class="line-clamp-1 w-48"><Text>One clamp from a class, <Strong>bold</Strong> and <Link to="https://example.com">a link</Link> past it</Text></Col>
  <Text class="truncate w-48">Truncated text that runs on past one line</Text>
  <For each={local.rows}><Row class="w-48"><Text lines={1} expandable>{item}: a row long enough to be cut on one line</Text></Row></For>
</View>"#;
    let mut whole = Shown::with(src);
    let mut s = Shown::with("");
    let pane = s.pane.clone();
    for (i, c) in src.char_indices() {
        let chunk = &src[i..i + c.len_utf8()];
        s.cx.update(|cx| {
            pane.update(cx, |p, cx| {
                p.append(chunk, cx);
            })
        });
        s.frame();
    }
    assert_eq!(s.counts(), whole.counts());
    assert_eq!(
        whole.counts().0,
        3,
        "the expandable texts: {:?}",
        whole.counts()
    );
}

fn main() {
    run(&[
        (
            "the_last_cut_line_reaches_the_edge",
            the_last_cut_line_reaches_the_edge,
        ),
        (
            "the_link_appears_when_streamed_words_stop_fitting",
            the_link_appears_when_streamed_words_stop_fitting,
        ),
        (
            "the_link_shows_only_under_text_that_was_cut",
            the_link_shows_only_under_text_that_was_cut,
        ),
        (
            "the_link_comes_and_goes_as_the_column_widens_and_narrows",
            the_link_comes_and_goes_as_the_column_widens_and_narrows,
        ),
        (
            "a_link_past_the_cut_cannot_be_reached",
            a_link_past_the_cut_cannot_be_reached,
        ),
        (
            "a_visible_link_in_a_clamp_is_followed_beside_another_linked_text",
            a_visible_link_in_a_clamp_is_followed_beside_another_linked_text,
        ),
        (
            "each_row_of_a_for_opens_on_its_own",
            each_row_of_a_for_opens_on_its_own,
        ),
        (
            "every_prefix_of_a_clamped_view_draws",
            every_prefix_of_a_clamped_view_draws,
        ),
    ]);
}
