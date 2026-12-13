// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Headless view tests for `Image`: hostile pictures, changing assets and asking again, and
//! a picture held to the width of its column.
//!
//! Like `live.rs`, this file has its own `main`: the UI platform must be created on the main
//! thread. It needs these lines in `crates/views-gpui/Cargo.toml`:
//!
//! ```toml
//! [[test]]
//! name = "image_limits"
//! harness = false
//! ```

#[path = "image_support/mod.rs"]
mod image_support;

use image_support::{Asked, Lcg, Shown, WIDTH, near, png_header, starts, view};

/// Given a PNG whose header says 30,000 by 30,000 pixels (900 million, over
/// the planned 16 million pixel budget), when it is granted and drawn, then the pane shows
/// the placeholder (`no image: Huge`) and has a `limit-image` diagnostic on the node.
fn a_picture_over_the_pixel_budget_is_refused() {
    let host = Asked::new();
    host.grant("huge", png_header(30_000, 30_000));
    let src = view(r#"  <Image asset="huge" alt="Huge" ratio="1/1" />"#);
    let mut s = Shown::open(&src, host, WIDTH);
    assert_eq!(s.notes(), ["no image: Huge"]);
    assert!(
        s.codes().iter().any(|c| c == "limit-image"),
        "{:?}",
        s.codes()
    );
}

/// Given a JPEG cut after its first bytes and a PNG header of 4 by 4 pixels
/// with no pixel data, when both are drawn, then the pane draws on, each keeps its 1/1 box,
/// and no diagnostic is about anything but the pictures.
fn truncated_pictures_keep_their_box() {
    let host = Asked::new();
    host.grant("cut-jpeg", b"\xff\xd8\xff\xe0\x00\x10JFIF\x00".to_vec());
    host.grant("cut-png", png_header(4, 4));
    let src = view(
        r#"  <Image asset="cut-jpeg" alt="Cut JPEG" ratio="1/1" />
  <Button>a</Button>
  <Image asset="cut-png" alt="Cut PNG" ratio="1/1" />
  <Button>b</Button>"#,
    );
    let mut s = Shown::open(&src, host, WIDTH);
    let w = s.width();
    for (above, below) in [("g1", "a"), ("a", "b")] {
        let h = s.between(above, below);
        assert!(near(h, w), "{below}: {h}");
    }
    assert!(s.codes().is_empty(), "{:?}", s.codes());
}

/// Given 120 assets made of the first bytes of a PNG, a JPEG, a WebP or a BMP
/// followed by random bytes of random length (GIFs are left out: a cut GIF never finishes
/// decoding today, ), when they are drawn and decoded, then nothing panics and every
/// box is a 1/1 box.
fn random_bytes_after_a_signature_never_panic() {
    let host = Asked::new();
    let mut g = Lcg(5);
    let mut body = String::new();
    let heads: Vec<_> = starts()
        .into_iter()
        .filter(|(n, _)| !n.starts_with("gif"))
        .collect();
    for i in 0..120 {
        let (_, head) = &heads[i % heads.len()];
        let len = (g.next() % 600) as usize;
        let mut bytes = head[..head.len() - 40].to_vec();
        bytes.extend(g.bytes(len));
        host.grant(&format!("r{i}"), bytes);
        body.push_str(&format!(
            "  <Image asset=\"r{i}\" alt=\"Random {i}\" ratio=\"1/1\" />\n"
        ));
    }
    body.push_str("  <Button>end</Button>\n");
    let mut s = Shown::open(&view(&body), host, 200.);
    let (w, gap) = (s.width(), s.gap());
    let all = s.between("g1", "end");
    let want = 120.0 * w + 119.0 * gap;
    assert!((all - want).abs() <= 120.0, "{all} against {want}");
}

/// Given a pane with an over-budget PNG, a truncated JPEG and bytes that are no
/// picture, when it has settled and the executor runs ten more times with no input, then the
/// pane has drawn at most one more frame: a failed picture schedules no frames of its own.
fn failed_pictures_schedule_no_frames() {
    let host = Asked::new();
    host.grant("huge", png_header(30_000, 30_000));
    host.grant("cut-jpeg", b"\xff\xd8\xff\xe0\x00\x10JFIF\x00".to_vec());
    let src = view(
        r#"  <Image asset="huge" alt="Huge" />
  <Image asset="cut-jpeg" alt="Cut" />
  <Image asset="not-a-picture" alt="Notes" />"#,
    );
    let mut s = Shown::open(&src, host, WIDTH);
    let before = s.frames();
    for _ in 0..10 {
        s.cx.run_until_parked();
    }
    s.frame();
    let after = s.frames();
    assert!(after <= before + 1, "{before} then {after}");
}

/// Given one granted and one denied picture, when the host grants the denied
/// one and the pane is told to retry, then the host is asked again for the denied name only
/// and the pane records `image: Late`.
fn a_retry_asks_only_for_what_was_refused() {
    let host = Asked::new();
    let src = view(
        r#"  <Image asset="harbour" alt="Harbour" />
  <Image asset="late" alt="Late" />"#,
    );
    let mut s = Shown::open(&src, host.clone(), WIDTH);
    assert_eq!(s.notes(), ["image: Harbour", "no image: Late"]);
    host.grant(
        "late",
        b"<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"4\" height=\"4\"/>".to_vec(),
    );
    let pane = s.pane.clone();
    pane.update(&mut s.cx, |p, cx| p.retry_images(cx));
    s.settle();
    assert_eq!(host.times("harbour"), 1);
    assert_eq!(host.times("late"), 2);
    assert_eq!(s.notes(), ["image: Harbour", "image: Late"]);
}

/// Given a 4/3 picture whose asset is chosen by state between two granted
/// names, when a button switches it ten times, then the box height never changes, the note
/// follows the name, and the host is asked once per name.
fn switching_the_asset_keeps_the_box() {
    let host = Asked::new();
    let src = view(
        r#"  <Image asset={["harbour", "dunes"][local.i]} alt={["Harbour", "Dunes"][local.i]} ratio="4/3" />
  <Button onClick={set(local.i, 1 - local.i)}>switch</Button>"#,
    );
    let mut s = Shown::open(&src, host.clone(), WIDTH);
    let first = s.between("g1", "switch");
    for n in 1..=10 {
        s.press_button("switch");
        let h = s.between("g1", "switch");
        assert!(near(h, first), "switch {n}: {h} against {first}");
        let want = if n % 2 == 1 {
            "image: Dunes"
        } else {
            "image: Harbour"
        };
        assert_eq!(s.notes(), [want], "switch {n}");
    }
    assert_eq!(host.times("harbour"), 1);
    assert_eq!(host.times("dunes"), 1);
}

/// Given a `For` of 500 rows whose image names one of three assets by the
/// row number, when it is drawn and decoded, then the host is asked three times in all.
fn five_hundred_rows_three_requests() {
    let host = Asked::new();
    let src = view(
        r#"  <For each={range(500)} as="i">
    <Image asset={["harbour", "dunes", "forest"][i % 3]} alt="Row" height="xs" />
  </For>"#,
    );
    let mut s = Shown::open(&src, host.clone(), WIDTH);
    s.frame();
    let mut asked = host.asked();
    asked.sort();
    assert_eq!(asked, ["dunes", "forest", "harbour"]);
}

/// Given `class="w-40"` on a 4/3 picture, when drawn, then the box is 40 size
/// steps wide (its height is that width by 3/4), not the column's width.
fn a_width_class_narrows_the_box() {
    let src = view(
        r#"  <Image asset="harbour" alt="Narrow" ratio="4/3" class="w-40" />
  <Button>a</Button>"#,
    );
    let mut s = Shown::open(&src, Asked::new(), WIDTH);
    let w = f32::from(views_gpui::style::size(40));
    let h = s.between("g1", "a");
    assert!(near(h, w * 3.0 / 4.0), "{h} against {}", w * 3.0 / 4.0);
}

/// Given a pane 240 wide and `class="w-96"` on a picture with no box (wider
/// than the column), when drawn, then the box is no wider than the column: its height, in
/// the square picture's own proportions, is at most the column's width.
fn a_width_wider_than_the_column_is_held_to_it() {
    let src = view(
        r#"  <Image asset="dunes" alt="Too wide" class="w-96" />
  <Button>a</Button>"#,
    );
    let mut s = Shown::open(&src, Asked::new(), 240.);
    let w = s.width();
    let h = s.between("g1", "a");
    assert!(h <= w + 1.0, "{h} against the column's {w}");
}

/// Given a pane 400 wide and `class="w-128"` on a 1/1 picture, when drawn,
/// then the box is no wider than the column: every picture is held to
/// `max-width: 100%` of its container.
fn a_picture_never_overflows_its_column() {
    let src = view(
        r#"  <Image asset="dunes" alt="Too wide" ratio="1/1" class="w-128" />
  <Button>a</Button>"#,
    );
    let mut s = Shown::open(&src, Asked::new(), 400.);
    let w = s.width();
    let h = s.between("g1", "a");
    assert!(h <= w + 1.0, "{h} against the column's {w}");
}

/// Given a GIF cut right after its signature (`GIF89a` and 40 zero bytes),
/// when the pane draws its first frame, then it is recorded as `no image: Cut GIF`: the
/// engine refuses a GIF whose blocks end before the trailer instead of handing it to the
/// decoder, which today never returns on it. This test draws one frame only and must stay
/// the last one in this file, because the decode it starts today does not end.
fn a_cut_gif_is_refused_before_decoding() {
    let host = Asked::new();
    host.grant("cut-gif", [&b"GIF89a"[..], &[0u8; 40]].concat());
    let src = view(r#"  <Image asset="cut-gif" alt="Cut GIF" ratio="1/1" />"#);
    let mut s = Shown::first_frame(&src, host, WIDTH);
    assert_eq!(s.notes(), ["no image: Cut GIF"]);
}

const TESTS: &[(&str, fn())] = &[
    (
        "a_picture_over_the_pixel_budget_is_refused",
        a_picture_over_the_pixel_budget_is_refused,
    ),
    (
        "truncated_pictures_keep_their_box",
        truncated_pictures_keep_their_box,
    ),
    (
        "random_bytes_after_a_signature_never_panic",
        random_bytes_after_a_signature_never_panic,
    ),
    (
        "failed_pictures_schedule_no_frames",
        failed_pictures_schedule_no_frames,
    ),
    (
        "a_retry_asks_only_for_what_was_refused",
        a_retry_asks_only_for_what_was_refused,
    ),
    (
        "switching_the_asset_keeps_the_box",
        switching_the_asset_keeps_the_box,
    ),
    (
        "five_hundred_rows_three_requests",
        five_hundred_rows_three_requests,
    ),
    (
        "a_width_class_narrows_the_box",
        a_width_class_narrows_the_box,
    ),
    (
        "a_width_wider_than_the_column_is_held_to_it",
        a_width_wider_than_the_column_is_held_to_it,
    ),
    (
        "a_picture_never_overflows_its_column",
        a_picture_never_overflows_its_column,
    ),
    (
        "a_cut_gif_is_refused_before_decoding",
        a_cut_gif_is_refused_before_decoding,
    ),
];

fn main() {
    image_support::run(TESTS);
}
