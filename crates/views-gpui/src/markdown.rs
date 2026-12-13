// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `<Markdown>`: a body of Markdown that stays behind the host like the rest of the view.
//! A link in it is opened by [`Host::open`](views_runtime::Host::open), exactly as the
//! `open(target)` action is, and by nothing else. A picture in it (`![alt](name)`, a
//! reference image or an HTML `<img>`) is asked of [`Host::image`](views_runtime::Host::image)
//! by name, exactly as an `<Image asset>` is: a URL or a path never reaches the host. The body
//! is drawn exactly as written; the text view gets the pictures it draws from the pane, which
//! hands it only bytes the host gave, so a refused picture is not loaded and nothing in a body
//! is ever fetched. A refused picture written in Markdown shows its alt text, in muted type,
//! where the picture would be; one written as an HTML tag draws nothing. While the body
//! streams in it is drawn settled ([`settle`](views_runtime::markdown::settle)).

mod scan;

use std::{
    collections::{HashMap, HashSet},
    hash::{DefaultHasher, Hash, Hasher},
    sync::Arc,
};
use ui::{
    AnyElement, App, ClickEvent, Context, Hsla, ImageCacheError, ImageSource, InteractiveElement,
    IntoElement, MouseButton, ParentElement, StatefulInteractiveElement, Styled, TestSupportExt,
    Window,
    base::TestTextExt,
    component::text::{
        MarkdownExtensions, MarkdownNode, MarkdownParseContext, MarkdownPlugin, TextView,
        markdown_ast::Node,
    },
    div,
};
use views_ir::NodeId;
use views_runtime::Frame;

pub(crate) use scan::Picture;
use scan::pictures;

use crate::{ViewPane, style};

/// A source for a picture the host did not give: it fails at once, so nothing is fetched.
fn refused() -> ImageSource {
    ImageSource::Custom(Arc::new(|_, _| {
        Some(Err(ImageCacheError::Asset("refused by the host".into())))
    }))
}

/// The name of the nodes that stand for refused pictures.
const REFUSED: &str = "refused-picture";

/// The pictures of a body the host did not give, by where each starts in the source: each is
/// drawn as its alt text, muted, where the picture would be.
struct Refused {
    at: Arc<HashSet<usize>>,
    muted: Hsla,
}

impl MarkdownPlugin for Refused {
    fn name(&self) -> &str {
        REFUSED
    }

    fn parse(&self, node: &Node, cx: &MarkdownParseContext<'_>) -> Option<MarkdownNode> {
        let alt = match node {
            Node::Image(i) => &i.alt,
            Node::ImageReference(i) => &i.alt,
            _ => return None,
        };
        let start = cx.offset() + node.position()?.start.offset;
        self.at
            .contains(&start)
            .then(|| MarkdownNode::new(REFUSED, start).text(alt.clone()))
    }

    fn render(&self, node: &MarkdownNode, _: &mut Window, _: &mut App) -> impl IntoElement {
        let at = node.data::<usize>().copied().unwrap_or_default();
        let alt = node.as_text().to_string();
        div()
            .id(ui::ElementId::Name(format!("{REFUSED}-{at}").into()))
            .test_support()
            .role(ui::Role::Image)
            .aria_label(alt.clone())
            .text_color(self.muted)
            .child(alt.clone())
            .test_alt_text(alt)
    }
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
        // While the body streams in, what its end leaves open is closed or held back, so no
        // frame shows raw syntax.
        let complete = self.rt.doc().node(id).is_none_or(|n| n.complete);
        let t = views_runtime::markdown::settle(&self.rt.text_raw(id, frame), complete);
        let key = self.key(id, frame);
        let pics = match self.markdown.get(&key) {
            Some((src, pics)) if *src == t => pics.clone(),
            _ => {
                let pics: Arc<[Picture]> = pictures(&t).into();
                self.markdown.insert(key, (t.clone(), pics.clone()));
                pics
            }
        };
        let names: Vec<String> = pics.iter().map(|p| p.name.clone()).collect();
        let granted: Vec<_> = self
            .rt
            .text_images(id, &frame.inst, &names)
            .into_iter()
            .map(|got| got.and_then(|img| self.picture_of(img)))
            .collect();
        self.note(id, frame, &t);
        let held_back: HashSet<usize> = pics
            .iter()
            .zip(&granted)
            .filter(|(p, g)| g.is_none() && !p.html)
            .map(|(p, _)| p.span.start)
            .collect();
        let drawn: HashMap<String, Arc<ui::Image>> = pics
            .iter()
            .zip(granted)
            .filter_map(|(p, g)| Some((p.name.trim().to_string(), g?)))
            .collect();
        // The body is read again only when the refused pictures change.
        let mut revision = DefaultHasher::new();
        let mut starts: Vec<usize> = held_back.iter().copied().collect();
        starts.sort_unstable();
        starts.hash(&mut revision);
        let extensions = MarkdownExtensions::default()
            .plugin(Refused {
                at: Arc::new(held_back),
                muted: style::tokens(cx).muted_foreground,
            })
            .parser_revision(revision.finish());
        let pane = cx.entity().downgrade();
        // Like other text, a body in a `select-none` subtree is not selected.
        let view = TextView::markdown(self.eid(id, frame), t)
            .selectable(!self.no_select)
            .markdown_extensions(extensions)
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
        self.classed(div().w_full().child(view), class, cx)
            .into_any_element()
    }
}
