// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `<Markdown>`: a body of Markdown that stays behind the host like the rest of the view.
//! A link in it is opened by [`Host::open`](views_runtime::Host::open), exactly as the
//! `open(target)` action is, and by nothing else. A picture in it (`![alt](name)`, a
//! reference image or an HTML `<img>`) is asked of [`Host::image`](views_runtime::Host::image)
//! by name, exactly as an `<Image asset>` is: a URL or a path never reaches the host, and a
//! refused picture is drawn as its alt text. Nothing in a body is fetched.

use std::{collections::HashMap, ops::Range, sync::Arc};

use markdown::{ParseOptions, mdast::Node};
use ui::{
    AnyElement, ClickEvent, Context, ImageCacheError, ImageSource, IntoElement, MouseButton,
    ParentElement, Styled, component::text::TextView, div,
};
use views_ir::NodeId;
use views_runtime::Frame;

use crate::{ViewPane, style};

/// A picture named in a Markdown body.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Picture {
    /// The bytes of the source it is written in.
    pub span: Range<usize>,
    /// The name it gives the picture (its URL in Markdown terms).
    pub name: String,
    /// What to draw in its place when it is refused.
    pub alt: String,
    /// Written as an HTML tag rather than in Markdown.
    pub html: bool,
}

/// The pictures in a Markdown body, in source order. The body is read with the same grammar
/// the text view draws it with, and with inline math off, so that a picture the view would
/// draw from prose between two dollar signs is found too.
pub(crate) fn pictures(src: &str) -> Vec<Picture> {
    let mut options = ParseOptions::gfm();
    options.constructs.math_text = false;
    options.constructs.math_flow = false;
    let Ok(root) = markdown::to_mdast(src, &options) else {
        return Vec::new();
    };
    let mut defs = HashMap::new();
    definitions(&root, &mut defs);
    let mut out = Vec::new();
    walk(src, &root, &defs, &mut out);
    out.sort_by_key(|p| p.span.start);
    out
}

fn definitions(node: &Node, defs: &mut HashMap<String, String>) {
    if let Node::Definition(d) = node {
        defs.entry(d.identifier.clone())
            .or_insert_with(|| d.url.clone());
    }
    for child in node.children().into_iter().flatten() {
        definitions(child, defs);
    }
}

fn walk(src: &str, node: &Node, defs: &HashMap<String, String>, out: &mut Vec<Picture>) {
    let span = node
        .position()
        .map(|p| p.start.offset..p.end.offset)
        .filter(|r| r.start <= r.end && src.get(r.clone()).is_some());
    match (node, span) {
        (Node::Image(i), Some(span)) => out.push(Picture {
            span,
            name: i.url.clone(),
            alt: i.alt.clone(),
            html: false,
        }),
        (Node::ImageReference(r), Some(span)) => out.push(Picture {
            span,
            name: defs.get(&r.identifier).cloned().unwrap_or_default(),
            alt: r.alt.clone(),
            html: false,
        }),
        (Node::Html(_), Some(span)) => out.extend(html_pictures(&src[span.clone()], span.start)),
        _ => {}
    }
    for child in node.children().into_iter().flatten() {
        walk(src, child, defs, out);
    }
}

/// The `<img>` tags (and `<image>`, which HTML reads as one) in raw HTML that starts at byte
/// `at` of the body.
fn html_pictures(html: &str, at: usize) -> Vec<Picture> {
    let lower = html.to_ascii_lowercase();
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(i) = lower[from..].find('<').map(|i| i + from) {
        from = i + 1;
        let rest = &lower[i + 1..];
        let tag = ["img", "image"].into_iter().find(|t| {
            rest.starts_with(t)
                && rest[t.len()..]
                    .chars()
                    .next()
                    .is_none_or(|c| c.is_ascii_whitespace() || c == '/' || c == '>')
        });
        let Some(tag) = tag else {
            continue;
        };
        let (attrs, end) = attributes(html, i + 1 + tag.len());
        let get = |k: &str| {
            attrs
                .iter()
                .find(|(n, _)| n == k)
                .map(|(_, v)| v.clone())
                .unwrap_or_default()
        };
        out.push(Picture {
            span: at + i..at + end,
            name: get("src"),
            alt: get("alt"),
            html: true,
        });
        from = end.max(from);
    }
    out
}

/// The attributes of a tag whose name ends at byte `i`, lowercased by name, and the byte
/// after the tag's `>` (the end of the text when it is not closed).
fn attributes(html: &str, mut i: usize) -> (Vec<(String, String)>, usize) {
    let b = html.as_bytes();
    let mut out = Vec::new();
    loop {
        while i < b.len() && (b[i].is_ascii_whitespace() || b[i] == b'/') {
            i += 1;
        }
        if i >= b.len() {
            return (out, b.len());
        }
        if b[i] == b'>' {
            return (out, i + 1);
        }
        let start = i;
        while i < b.len() && !b[i].is_ascii_whitespace() && !b"=>/".contains(&b[i]) {
            i += 1;
        }
        let name = html[start..i].to_ascii_lowercase();
        while i < b.len() && b[i].is_ascii_whitespace() {
            i += 1;
        }
        let mut value = String::new();
        if i < b.len() && b[i] == b'=' {
            i += 1;
            while i < b.len() && b[i].is_ascii_whitespace() {
                i += 1;
            }
            if i < b.len() && (b[i] == b'"' || b[i] == b'\'') {
                let q = b[i];
                let s = i + 1;
                i = s;
                while i < b.len() && b[i] != q {
                    i += 1;
                }
                value = html[s..i].to_string();
                i = (i + 1).min(b.len());
            } else {
                let s = i;
                while i < b.len() && !b[i].is_ascii_whitespace() && b[i] != b'>' {
                    i += 1;
                }
                value = html[s..i].to_string();
            }
        }
        if !name.is_empty() {
            out.push((name, value));
        }
    }
}

/// The body with every picture that `keep` refuses written as its alt text, so the text view
/// draws words where the picture would be and has no image to load.
pub(crate) fn without_refused(src: &str, pics: &[Picture], keep: impl Fn(usize) -> bool) -> String {
    let mut out = String::with_capacity(src.len());
    let mut at = 0;
    for (i, p) in pics.iter().enumerate() {
        if keep(i) || p.span.start < at {
            continue;
        }
        out.push_str(&src[at..p.span.start]);
        let alt = p.alt.replace(['\n', '\r'], " ");
        if p.html {
            for c in alt.chars() {
                match c {
                    '<' => out.push_str("&lt;"),
                    '>' => out.push_str("&gt;"),
                    '&' => out.push_str("&amp;"),
                    c => out.push(c),
                }
            }
        } else {
            for c in alt.chars() {
                if c.is_ascii_punctuation() {
                    out.push('\\');
                }
                out.push(c);
            }
        }
        at = p.span.end;
    }
    out.push_str(&src[at..]);
    out
}

/// A source for a picture the host did not give: it fails at once, so nothing is fetched and
/// the text view draws its fallback.
fn refused() -> ImageSource {
    ImageSource::Custom(Arc::new(|_, _| {
        Some(Err(ImageCacheError::Asset("refused by the host".into())))
    }))
}

/// Whether a press on a link follows it: the primary or middle button, a key or a tap.
fn follows(event: &ClickEvent) -> bool {
    match event {
        ClickEvent::Mouse(click) => {
            matches!(click.up.button, MouseButton::Left | MouseButton::Middle)
        }
        ClickEvent::Keyboard(_) => true,
        ClickEvent::Touch(click) => !click.long_press,
    }
}

impl ViewPane {
    pub(crate) fn markdown_el(
        &mut self,
        id: NodeId,
        frame: &Frame,
        class: Option<&str>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let t = self.rt.text_raw(id, frame);
        let pics = match self.markdown.get(&id) {
            Some((src, pics)) if *src == t => pics.clone(),
            _ => {
                let pics: Arc<[Picture]> = pictures(&t).into();
                self.markdown.insert(id, (t.clone(), pics.clone()));
                pics
            }
        };
        let names: Vec<String> = pics.iter().map(|p| p.name.clone()).collect();
        let granted: Vec<_> = self
            .rt
            .text_images(id, &names)
            .into_iter()
            .map(|got| got.and_then(|img| self.picture_of(img)))
            .collect();
        let body = without_refused(&t, &pics, |i| granted[i].is_some());
        self.note(id, frame, &body);
        let drawn: HashMap<String, Arc<ui::Image>> = pics
            .iter()
            .zip(granted)
            .filter_map(|(p, g)| Some((p.name.trim().to_string(), g?)))
            .collect();
        let pane = cx.entity().downgrade();
        let view = TextView::markdown(self.eid(id, frame), body)
            .image_source(move |uri| match drawn.get(uri.as_ref().trim()) {
                Some(pic) => ImageSource::Image(pic.clone()),
                None => refused(),
            })
            .on_link_click(move |url, event, _, cx| {
                if !follows(event) {
                    return;
                }
                cx.stop_propagation();
                let url = url.to_string();
                let _ = pane.update(cx, |pane, cx| {
                    let effects = pane.rt.open_link(id, "link", &url);
                    pane.took(effects, cx);
                    cx.notify();
                });
            });
        style::apply(div().w_full().child(view), class, cx).into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(src: &str) -> Vec<(String, String, bool)> {
        pictures(src)
            .into_iter()
            .map(|p| {
                assert!(src.get(p.span.clone()).is_some());
                (p.name, p.alt, p.html)
            })
            .collect()
    }

    #[test]
    fn every_kind_of_picture_is_found() {
        let src = "A ![Harbour](https://example.com/h.png) and ![Map][m].\n\n\
                   [m]: private-map\n\n\
                   <p><IMG alt=\"Logo\" src='logo'></p>\n\n\
                   Inline <img src=x.png> and $5 ![Cost](cost) $10.\n\n\
                   [![Badge](badge)](doc:1) `![code](no)`\n";
        assert_eq!(
            names(src),
            [
                ("https://example.com/h.png", "Harbour", false),
                ("private-map", "Map", false),
                ("logo", "Logo", true),
                ("x.png", "", true),
                ("cost", "Cost", false),
                ("badge", "Badge", false),
            ]
            .map(|(a, b, c)| (a.to_string(), b.to_string(), c))
        );
    }

    #[test]
    fn a_refused_picture_becomes_its_alt_text() {
        let src = "See ![A *b*](x) and [![Badge](badge)](doc:1) <img alt=\"<1>\" src=y>";
        let pics = pictures(src);
        assert_eq!(
            without_refused(src, &pics, |_| false),
            "See A b and [Badge](doc:1) &lt;1&gt;"
        );
        // A granted one stays as written.
        assert_eq!(
            without_refused(src, &pics, |i| i == 1),
            "See A b and [![Badge](badge)](doc:1) &lt;1&gt;"
        );
        assert!(pictures(&without_refused(src, &pics, |_| false)).is_empty());
    }

    #[test]
    fn alt_text_is_written_so_it_reads_as_words() {
        let src = "![a_[b](c)](u)";
        let pics = pictures(src);
        let out = without_refused(src, &pics, |_| false);
        assert!(pictures(&out).is_empty(), "{out}");
        assert!(out.starts_with("a\\_b"), "{out}");
    }

    #[test]
    fn a_body_with_no_pictures_is_unchanged() {
        let src = "# Title\n\nText with [a link](doc:2) and `![code](x)`.\n";
        assert!(pictures(src).is_empty());
        assert_eq!(without_refused(src, &[], |_| false), src);
    }
}
