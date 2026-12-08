// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! While streaming, source past the source limit is not kept: `Artifact::append` stops
//! growing its text where parsing stops, and the map still says `limit-source`.

use views_ir::{Artifact, Doc, Edit, Limits};

fn lim() -> Limits {
    Limits::default()
}

fn count(d: &Doc, code: &str) -> usize {
    d.diagnostics.iter().filter(|x| x.code == code).count()
}

struct Rng(u64);

impl Rng {
    fn below(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % n.max(1)
    }
}

/// Split `src` into chunks of 1 to `max` bytes, on character boundaries.
fn chunks<'a>(src: &'a str, rng: &mut Rng, max: usize) -> Vec<&'a str> {
    let mut out = vec![];
    let mut at = 0;
    while at < src.len() {
        let mut end = (at + 1 + rng.below(max as u64) as usize).min(src.len());
        while !src.is_char_boundary(end) {
            end += 1;
        }
        out.push(&src[at..end]);
        at = end;
    }
    out
}

/// Given an artifact with a 100-byte source limit, when 1,000 bytes are streamed into it, then
/// its source is no longer than 100 bytes and the map still says `limit-source`.
#[test]
fn streaming_keeps_no_more_source_than_the_limit() {
    let small = Limits {
        max_source: 100,
        ..lim()
    };
    let src = format!("<View>{}</View>", "<Text>abc</Text>".repeat(62));
    let mut art = Artifact::create("", small);
    for chunk in chunks(&src, &mut Rng(14), 30) {
        art.append(chunk);
    }
    assert_eq!(count(art.doc(), "limit-source"), 1);
    assert!(
        art.source().len() <= small.max_source,
        "kept {} bytes",
        art.source().len()
    );
}

/// Given an artifact whose source was cut while streaming, when its map is compared with a
/// fresh build of its kept source plus the bytes that were dropped, then the two maps are the
/// same: dropping the bytes changes nothing a reader sees.
#[test]
fn dropping_the_bytes_past_the_limit_changes_no_node() {
    let small = Limits {
        max_source: 64,
        ..lim()
    };
    let src = "<View><Text>one</Text><Text>two</Text><Text>three</Text><Text>four</Text></View>";
    let mut art = Artifact::create("", small);
    for chunk in chunks(src, &mut Rng(2), 9) {
        art.append(chunk);
    }
    let whole = Doc::parse(src, &small);
    assert_eq!(art.doc().nodes, whole.nodes);
    assert!(src.starts_with(art.source()));
    assert!(art.source().len() <= small.max_source);
}

/// Given random chunkings of a stream four times the source limit, when each chunk is appended,
/// then after every chunk the kept source is a prefix of the stream and at most the limit, cut
/// on a character boundary.
#[test]
fn the_kept_source_is_always_a_bounded_prefix() {
    let small = Limits {
        max_source: 200,
        ..lim()
    };
    let src = format!("<View>{}</View>", "<Text>é€😀</Text>".repeat(40));
    let mut rng = Rng(0x5eed_0014);
    for _ in 0..20 {
        let mut art = Artifact::create("", small);
        for chunk in chunks(&src, &mut rng, 50) {
            art.append(chunk);
            assert!(src.starts_with(art.source()));
            assert!(
                art.source().len() <= small.max_source,
                "{}",
                art.source().len()
            );
        }
    }
}

/// Given 8 MB streamed in 4 KB chunks into an artifact with the default limits, when all is
/// appended, then the artifact holds at most 256 KB of source.
#[test]
fn eight_megabytes_streamed_hold_at_most_the_source_limit() {
    let block = format!("<Text>{}</Text>", "m".repeat(4_083));
    let mut art = Artifact::create("<View>", lim());
    for _ in 0..2_048 {
        art.append(&block);
    }
    assert!(
        art.source().len() <= lim().max_source,
        "kept {} bytes",
        art.source().len()
    );
}

/// Given an artifact whose source has reached its 120-byte limit, when 40 more chunks are
/// appended, then no append returns a patch and the map stays the same.
#[test]
fn appends_after_the_source_limit_change_nothing() {
    let small = Limits {
        max_source: 120,
        ..Limits::default()
    };
    let src = format!("<View>{}</View>", "<Text>abc</Text>".repeat(20));
    let mut art = Artifact::create("", small);
    art.append(&src[..200]);
    let before = art.doc().nodes.clone();
    for _ in 0..40 {
        let patches = art.append("<Text>more</Text>");
        assert!(patches.is_empty(), "{patches:?}");
    }
    assert_eq!(art.doc().nodes, before);
}

/// Given a stream cut at the source limit, when it is compared with a build of the whole
/// stream, then both carry the same diagnostics, and a later replacement within the limit
/// drops `limit-source` again.
#[test]
fn a_cut_stream_reports_like_a_whole_build_and_a_replace_clears_it() {
    let small = Limits {
        max_source: 80,
        ..lim()
    };
    let src = format!("<View>{}</View>", "<Text>abc</Text>".repeat(12));
    let mut art = Artifact::create("", small);
    for chunk in chunks(&src, &mut Rng(31), 13) {
        art.append(chunk);
    }
    assert_eq!(art.dropped(), src.len() - art.source().len());
    assert_eq!(art.doc().diagnostics, Doc::parse(&src, &small).diagnostics);
    art.replace_source("<View><Text>short</Text></View>".into());
    assert_eq!(art.dropped(), 0);
    assert_eq!(count(art.doc(), "limit-source"), 0);
    assert_eq!(
        art.doc().diagnostics,
        Doc::parse(art.source(), &small).diagnostics
    );
}

/// Given a host that mirrors a stream by applying each append's patches to its own map and
/// reading the diagnostics after each append, when the stream passes the source limit, then
/// the very append that cuts the source shows `limit-source`, the mirror built from patches
/// alone has the same nodes, and no patch carries the cut.
#[test]
fn a_host_that_follows_patches_learns_of_the_cut_from_the_diagnostics() {
    let small = Limits {
        max_source: 90,
        ..lim()
    };
    let src = format!("<View>{}</View>", "<Text>abc</Text>".repeat(10));
    let mut art = Artifact::create("", small);
    let mut mirror = art.doc().clone();
    let mut cut_at = None;
    for (i, chunk) in chunks(&src, &mut Rng(77), 11).into_iter().enumerate() {
        let patches = art.append(chunk);
        views_ir::apply(&mut mirror, &patches);
        let cut = count(art.doc(), "limit-source") == 1;
        assert_eq!(cut, art.dropped() > 0, "chunk {i}");
        if cut && cut_at.is_none() {
            cut_at = Some(i);
        }
    }
    assert!(cut_at.is_some());
    assert_eq!(mirror.nodes, art.doc().nodes);
}

/// Given a stream cut at the source limit, when an edit changes the text that was kept, then
/// the edit is applied, the cut stays (`dropped` and one `limit-source` running from the new
/// end of the source to the end of the stream), and a later chunk is still dropped.
#[test]
fn an_edit_after_a_cut_keeps_the_cut() {
    let small = Limits {
        max_source: 80,
        ..lim()
    };
    let src = format!("<View>{}</View>", "<Text>abc</Text>".repeat(12));
    let mut art = Artifact::create("", small);
    for chunk in chunks(&src, &mut Rng(5), 9) {
        art.append(chunk);
    }
    let dropped = art.dropped();
    assert!(dropped > 0);
    art.apply_edits(&[Edit::new("<View><Text>abc", "<View><Text>a")])
        .expect("edit");
    assert!(art.source().starts_with("<View><Text>a</Text>"));
    assert_eq!(art.dropped(), dropped);
    assert_eq!(count(art.doc(), "limit-source"), 1);
    let span = art.doc().diagnostics[0].span.expect("span");
    assert_eq!(art.doc().diagnostics[0].code, "limit-source");
    assert_eq!(
        (span.start, span.end),
        (art.source().len(), art.source().len() + dropped)
    );
    let before = art.source().to_string();
    assert!(art.append("<Text>more</Text>").is_empty());
    assert_eq!(art.source(), before);
    assert_eq!(art.dropped(), dropped + "<Text>more</Text>".len());
}

/// Given a stream cut at the source limit, when an edit fails, then nothing changes: the
/// source, `dropped` and the diagnostics stay as they were.
#[test]
fn a_failed_edit_after_a_cut_changes_nothing() {
    let small = Limits {
        max_source: 80,
        ..lim()
    };
    let src = format!("<View>{}</View>", "<Text>abc</Text>".repeat(12));
    let mut art = Artifact::create("", small);
    art.append(&src);
    let (source, dropped, diags) = (
        art.source().to_string(),
        art.dropped(),
        art.doc().diagnostics.clone(),
    );
    assert!(art.apply_edits(&[Edit::new("<Nope>", "")]).is_err());
    assert_eq!(art.source(), source);
    assert_eq!(art.dropped(), dropped);
    assert_eq!(art.doc().diagnostics, diags);
}
