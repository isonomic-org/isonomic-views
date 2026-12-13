// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Pictures: bytes the host resolves by name, drawn in a box sized by tokens. Anything that
//! is not a picture (denied, missing, unknown bytes, a failed decode) is a placeholder that
//! shows the alt text.

use std::sync::Arc;

use ui::{
    AnyElement, Context, Image, ImageFormat, IntoElement, ObjectFit, ParentElement, Pixels, Styled,
    StyledImage, component::Icon, component::v_flex, div, img, px,
};
use views_ir::NodeId;
use views_runtime::Frame;

use crate::{ViewPane, style};

/// The format of image bytes, read from their first bytes. None when they are not an image
/// this renderer draws.
pub(crate) fn sniff(b: &[u8]) -> Option<ImageFormat> {
    if b.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some(ImageFormat::Png)
    } else if b.starts_with(b"\xff\xd8\xff") {
        Some(ImageFormat::Jpeg)
    } else if b.starts_with(b"GIF87a") || b.starts_with(b"GIF89a") {
        Some(ImageFormat::Gif)
    } else if b.len() >= 12 && b.starts_with(b"RIFF") && &b[8..12] == b"WEBP" {
        Some(ImageFormat::Webp)
    } else if b.starts_with(b"BM") && b.len() > 26 {
        Some(ImageFormat::Bmp)
    } else {
        let head = &b[..b.len().min(1024)];
        let text = String::from_utf8_lossy(head);
        let text = text.trim_start_matches('\u{feff}').trim_start();
        ((text.starts_with("<svg") || text.starts_with("<?xml") || text.starts_with("<!--"))
            && text.contains("<svg"))
        .then_some(ImageFormat::Svg)
    }
}

/// The host's bytes for one asset name and the picture made from them, if they are one.
pub(crate) type Picture = (Arc<[u8]>, Option<Arc<Image>>);

/// `"16/9"` as a number. Only the catalog's ratios reach here; anything else is None.
pub(crate) fn ratio(s: &str) -> Option<f32> {
    let (w, h) = s.split_once('/')?;
    let (w, h) = (w.trim().parse::<f32>().ok()?, h.trim().parse::<f32>().ok()?);
    (w > 0.0 && h > 0.0).then_some(w / h)
}

/// How an image's box gets its height.
#[derive(Clone, Copy)]
enum Shape {
    Ratio(f32),
    Height(Pixels),
    /// As wide as its container, in the picture's own proportions.
    Natural,
}

impl ViewPane {
    /// The picture a node's `prop` names, ready to draw. None when there is none to draw; the
    /// runtime has recorded why.
    pub(crate) fn picture(&mut self, id: NodeId, prop: &str, frame: &Frame) -> Option<Arc<Image>> {
        let found = self.rt.image(id, prop, frame).ok()??;
        self.picture_of(found)
    }

    /// The picture made from bytes the host gave, kept while the bytes are the same. None
    /// when they are not a picture this renderer draws.
    pub(crate) fn picture_of(&mut self, found: views_runtime::HostImage) -> Option<Arc<Image>> {
        let views_runtime::HostImage { name, bytes, .. } = found;
        if let Some((have, pic)) = self.pictures.get(&name)
            && Arc::ptr_eq(have, &bytes)
        {
            return pic.clone();
        }
        let pic = sniff(&bytes).map(|f| Arc::new(Image::from_bytes(f, bytes.to_vec())));
        self.pictures.insert(name, (bytes, pic.clone()));
        pic
    }

    pub(crate) fn image_el(
        &mut self,
        id: NodeId,
        frame: &Frame,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = style::tokens(cx);
        let alt = self.s(id, "alt", frame).unwrap_or_default();
        let shape = match (
            self.s(id, "ratio", frame).as_deref().and_then(ratio),
            self.s(id, "height", frame),
        ) {
            (Some(r), _) => Shape::Ratio(r),
            (None, Some(h)) => Shape::Height(px(views_catalog::size_px(&h))),
            (None, None) => Shape::Natural,
        };
        let radius = match self.s(id, "rounded", frame).as_deref() {
            Some("none") => px(0.),
            Some("lg") => theme.radius_lg,
            Some("full") => style::round(),
            _ => theme.radius,
        };
        let fit = match self.s(id, "fit", frame).as_deref() {
            Some("contain") => ObjectFit::Contain,
            Some("fill") => ObjectFit::Fill,
            _ => ObjectFit::Cover,
        };
        let placeholder = {
            let (theme, alt) = (theme.clone(), alt.clone());
            move |show_alt: bool| {
                let b = div()
                    .w_full()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap_1()
                    .p_3()
                    .rounded(radius)
                    .bg(theme.muted)
                    .text_sm()
                    .text_color(theme.muted_foreground);
                let b = match shape {
                    Shape::Ratio(r) => b.aspect_ratio(r),
                    Shape::Height(h) => b.h(h),
                    Shape::Natural => b.h(px(views_catalog::size_px("sm"))),
                };
                if !show_alt {
                    return b.into_any_element();
                }
                b.children(style::icon("image").map(Icon::new))
                    .child(div().text_center().child(alt.clone()))
                    .into_any_element()
            }
        };
        let body = match self.picture(id, "asset", frame) {
            Some(pic) => {
                self.note(id, frame, &format!("image: {alt}"));
                let (failed, loading) = (placeholder.clone(), placeholder.clone());
                // The box is the picture element itself, so its rounded corners are the
                // box's. A full height inside a parent of no fixed height counts as none, and
                // the height then follows from the width and the ratio (the picture's own
                // when none is asked for).
                let picture = img(pic)
                    .w_full()
                    .rounded(radius)
                    .object_fit(fit)
                    .with_fallback(move || failed(true))
                    .with_loading(move || loading(false));
                match shape {
                    Shape::Ratio(r) => picture.h_full().aspect_ratio(r),
                    Shape::Height(h) => picture.h(h),
                    Shape::Natural => picture.h_full(),
                }
                .into_any_element()
            }
            None => {
                self.note(id, frame, &format!("no image: {alt}"));
                placeholder(true)
            }
        };
        let class = self.class(id);
        // A width class narrows the picture, but it is never wider than its column.
        let mut e = v_flex().w_full().max_w_full().gap_1().child(body);
        if let Some(c) = self.s(id, "caption", frame) {
            e = e.child(div().text_sm().text_color(theme.muted_foreground).child(c));
        }
        self.classed(e, class.as_deref(), cx).into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::{ImageFormat, ratio, sniff};

    #[test]
    fn formats_are_read_from_the_bytes() {
        assert_eq!(sniff(b"\x89PNG\r\n\x1a\nrest"), Some(ImageFormat::Png));
        assert_eq!(sniff(b"\xff\xd8\xff\xe0"), Some(ImageFormat::Jpeg));
        assert_eq!(sniff(b"GIF89a.."), Some(ImageFormat::Gif));
        assert_eq!(sniff(b"RIFF\0\0\0\0WEBPVP8 "), Some(ImageFormat::Webp));
        assert_eq!(
            sniff(b"\xef\xbb\xbf  <?xml version=\"1.0\"?><svg xmlns=\"x\"/>"),
            Some(ImageFormat::Svg)
        );
        assert_eq!(sniff(b"<svg viewBox=\"0 0 1 1\"/>"), Some(ImageFormat::Svg));
        for not in [
            &b""[..],
            b"BM",
            b"RIFF",
            b"<html><svg/>",
            b"plain text",
            b"\0\0\0",
        ] {
            assert_eq!(sniff(not), None, "{not:?}");
        }
    }

    #[test]
    fn ratios_are_positive_fractions() {
        assert_eq!(ratio("16/9"), Some(16.0 / 9.0));
        for bad in ["", "16", "0/9", "16/0", "a/b", "-1/2"] {
            assert_eq!(ratio(bad), None, "{bad}");
        }
    }
}
