// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Pictures the host hands over are vetted before any decoder sees them: the size a picture
//! declares in its header is held to a pixel budget, a GIF or WebP that ends before its last
//! block is refused, and an SVG keeps only what its own bytes hold.

use std::sync::Arc;

/// The most pixels a picture may declare, in all its frames' screen: 16 million.
pub const MAX_IMAGE_PIXELS: u64 = 16_000_000;

/// Why a picture is not handed to a decoder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Refusal {
    /// Its header declares more pixels than the budget.
    TooLarge(u64, u64),
    /// It ends before its last block: a decoder may never finish it.
    Cut(&'static str),
}

impl Refusal {
    pub(crate) fn message(&self, name: &str) -> String {
        match self {
            Refusal::TooLarge(w, h) => format!(
                "image '{name}' is {w} by {h} pixels, over the limit of {} million",
                MAX_IMAGE_PIXELS / 1_000_000
            ),
            Refusal::Cut(kind) => format!("image '{name}' is a {kind} that ends early"),
        }
    }
}

/// The bytes to hand to a decoder, or why not. An SVG that points outside itself (a file, an
/// address) has those references taken out; anything else is passed as it is.
pub(crate) fn vet(bytes: Arc<[u8]>) -> Result<Arc<[u8]>, Refusal> {
    let b = &bytes[..];
    if b.starts_with(b"GIF87a") || b.starts_with(b"GIF89a") {
        // The trailer is the last byte of a whole GIF.
        if b.len() < 14 || b.last() != Some(&0x3b) {
            return Err(Refusal::Cut("GIF"));
        }
    }
    if b.len() >= 12 && b.starts_with(b"RIFF") && &b[8..12] == b"WEBP" {
        let riff = u32::from_le_bytes([b[4], b[5], b[6], b[7]]) as usize;
        if riff.saturating_add(8) > b.len() {
            return Err(Refusal::Cut("WebP"));
        }
    }
    if let Some((w, h)) = size(b)
        && w.saturating_mul(h) > MAX_IMAGE_PIXELS
    {
        return Err(Refusal::TooLarge(w, h));
    }
    if is_svg(b) {
        return Ok(own_only(b).map_or(bytes, Arc::from));
    }
    Ok(bytes)
}

/// The width and height a picture's header declares, when it is a format read here.
pub(crate) fn size(b: &[u8]) -> Option<(u64, u64)> {
    let be32 = |i: usize| Some(u32::from_be_bytes(b.get(i..i + 4)?.try_into().ok()?) as u64);
    let le16 = |i: usize| Some(u16::from_le_bytes(b.get(i..i + 2)?.try_into().ok()?) as u64);
    let le24 = |i: usize| {
        let s = b.get(i..i + 3)?;
        Some(u32::from_le_bytes([s[0], s[1], s[2], 0]) as u64)
    };
    if b.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Some((be32(16)?, be32(20)?));
    }
    if b.starts_with(b"GIF8") {
        return Some((le16(6)?, le16(8)?));
    }
    if b.starts_with(b"BM") {
        let w = i32::from_le_bytes(b.get(18..22)?.try_into().ok()?);
        let h = i32::from_le_bytes(b.get(22..26)?.try_into().ok()?);
        return Some((w.unsigned_abs() as u64, h.unsigned_abs() as u64));
    }
    if b.len() >= 16 && b.starts_with(b"RIFF") && &b[8..12] == b"WEBP" {
        return match &b[12..16] {
            b"VP8X" => Some((le24(24)? + 1, le24(27)? + 1)),
            b"VP8 " => Some((le16(26)? & 0x3fff, le16(28)? & 0x3fff)),
            b"VP8L" => {
                let v = u32::from_le_bytes(b.get(21..25)?.try_into().ok()?) as u64;
                Some(((v & 0x3fff) + 1, ((v >> 14) & 0x3fff) + 1))
            }
            _ => None,
        };
    }
    if b.starts_with(b"\xff\xd8") {
        return jpeg_size(b);
    }
    None
}

/// The size in a JPEG's frame header, found by walking its segments.
fn jpeg_size(b: &[u8]) -> Option<(u64, u64)> {
    let be16 = |i: usize| Some(u16::from_be_bytes(b.get(i..i + 2)?.try_into().ok()?) as u64);
    let mut i = 2;
    while i + 4 <= b.len() {
        if b[i] != 0xff {
            return None;
        }
        let marker = b[i + 1];
        if marker == 0xff {
            i += 1;
            continue;
        }
        if marker == 0x01 || (0xd0..=0xd8).contains(&marker) {
            i += 2;
            continue;
        }
        let len = be16(i + 2)? as usize;
        let frame = matches!(marker, 0xc0..=0xcf) && !matches!(marker, 0xc4 | 0xc8 | 0xcc);
        if frame {
            return Some((be16(i + 7)?, be16(i + 5)?));
        }
        i += 2 + len;
    }
    None
}

/// Whether bytes are an SVG document, as the renderer reads them.
fn is_svg(b: &[u8]) -> bool {
    let head = String::from_utf8_lossy(&b[..b.len().min(1024)]);
    let t = head.trim_start_matches('\u{feff}').trim_start();
    (t.starts_with("<svg") || t.starts_with("<?xml") || t.starts_with("<!--")) && t.contains("<svg")
}

/// An SVG with every reference outside itself emptied: an `href` (or `xlink:href`) that is
/// not a fragment (`#id`) or a data URL, and any `@import`. None when there is nothing to
/// take out.
fn own_only(b: &[u8]) -> Option<Vec<u8>> {
    let mut out = b.to_vec();
    let mut changed = false;
    let mut i = 0;
    while let Some(at) = find(&out, b"href", i) {
        i = at + 4;
        let mut j = i;
        while out.get(j).is_some_and(|c| c.is_ascii_whitespace()) {
            j += 1;
        }
        if out.get(j) != Some(&b'=') {
            continue;
        }
        j += 1;
        while out.get(j).is_some_and(|c| c.is_ascii_whitespace()) {
            j += 1;
        }
        let Some(&quote) = out.get(j).filter(|q| **q == b'"' || **q == b'\'') else {
            continue;
        };
        let start = j + 1;
        let Some(len) = out[start..].iter().position(|c| *c == quote) else {
            continue;
        };
        let value = String::from_utf8_lossy(&out[start..start + len]);
        let value = value.trim().to_ascii_lowercase();
        if !(value.starts_with('#') || value.starts_with("data:")) {
            out.drain(start..start + len);
            changed = true;
        }
        i = start;
    }
    while let Some(at) = find(&out, b"@import", 0) {
        out.drain(at..at + 1);
        changed = true;
    }
    changed.then_some(out)
}

fn find(hay: &[u8], needle: &[u8], from: usize) -> Option<usize> {
    hay.get(from..)?
        .windows(needle.len())
        .position(|w| w.eq_ignore_ascii_case(needle))
        .map(|p| p + from)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png(w: u32, h: u32) -> Vec<u8> {
        let mut b = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR".to_vec();
        b.extend(w.to_be_bytes());
        b.extend(h.to_be_bytes());
        b
    }

    #[test]
    fn sizes_are_read_from_headers() {
        assert_eq!(size(&png(30_000, 20)), Some((30_000, 20)));
        assert_eq!(size(b"GIF89a\x10\x00\x20\x00"), Some((16, 32)));
        let mut jpeg = b"\xff\xd8\xff\xe0\x00\x04ab".to_vec();
        jpeg.extend(b"\xff\xc0\x00\x11\x08\x01\x00\x02\x00");
        assert_eq!(size(&jpeg), Some((512, 256)));
        assert_eq!(size(b"\xff\xd8\xff\xe0\x00\x10JFIF\x00"), None);
        assert_eq!(size(b"<svg/>"), None);
    }

    #[test]
    fn over_the_budget_or_cut_is_refused() {
        let big: Arc<[u8]> = png(30_000, 30_000).into();
        assert_eq!(vet(big), Err(Refusal::TooLarge(30_000, 30_000)));
        let strip: Arc<[u8]> = png(1, 20_000).into();
        assert!(vet(strip).is_ok());
        let cut: Arc<[u8]> = [&b"GIF89a"[..], &[0u8; 40]].concat().into();
        assert_eq!(vet(cut), Err(Refusal::Cut("GIF")));
        let webp: Arc<[u8]> = b"RIFF\xff\x00\x00\x00WEBPVP8 ".to_vec().into();
        assert_eq!(vet(webp), Err(Refusal::Cut("WebP")));
    }

    #[test]
    fn an_svg_keeps_only_its_own_references() {
        let svg = br##"<svg xmlns:xlink="x"><image href="/etc/a.svg"/><image xlink:href = 'https://a.example/b.png'/><use href="#me"/><image href="data:image/png;base64,AA"/><style>@import url(a.css);</style></svg>"##;
        let out = vet(Arc::from(&svg[..])).expect("kept");
        let out = String::from_utf8_lossy(&out);
        assert!(out.contains(r#"<image href=""/>"#), "{out}");
        assert!(out.contains("xlink:href = ''"), "{out}");
        assert!(out.contains(r##"href="#me""##), "{out}");
        assert!(out.contains("data:image/png"), "{out}");
        assert!(!out.contains("@import"), "{out}");
    }

    #[test]
    fn random_bytes_never_panic() {
        let mut seed: u64 = 7;
        for n in 0..2000 {
            let mut b: Vec<u8> = match n % 6 {
                0 => b"\x89PNG\r\n\x1a\n".to_vec(),
                1 => b"GIF89a".to_vec(),
                2 => b"\xff\xd8".to_vec(),
                3 => b"RIFF\0\0\0\0WEBPVP8X".to_vec(),
                4 => b"BM".to_vec(),
                _ => b"<svg href=".to_vec(),
            };
            for _ in 0..(n % 40) {
                seed ^= seed << 13;
                seed ^= seed >> 7;
                seed ^= seed << 17;
                b.push(seed as u8);
            }
            let _ = vet(b.into());
        }
    }
}
