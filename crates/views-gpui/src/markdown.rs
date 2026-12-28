// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `<Markdown>`: a body of Markdown that stays behind the host like the rest of the view.
//! A link in it is opened by [`Host::open`](views_runtime::Host::open), exactly as the
//! `open(target)` action is, and by nothing else. A picture in it (`![alt](name)` or a
//! reference image) is asked of [`Host::image`](views_runtime::Host::image)
//! by name, exactly as an `<Image asset>` is: a URL or a path never reaches the host. The body
//! is drawn exactly as written; the text view gets the pictures it draws from the pane, which
//! hands it only bytes the host gave, so a refused picture is not loaded and nothing in a body
//! is ever fetched. A refused picture written in Markdown shows its alt text, in muted type,
//! where the picture would be. HTML in a body is never read as markup: a block of HTML is shown
//! whole as the text it is written as, and so is each tag inside a sentence, so no `<img>`,
//! `<script>` or other element in it is drawn or run. When a tag can't be told apart from the
//! text around it, the whole body is shown as plain text. Every code block is drawn by the same renderer as `Code`
//! (`code_block.rs`). While the body streams in it is drawn settled
//! ([`settle`](views_runtime::markdown::settle)).

mod scan;

use std::{
    collections::{HashMap, HashSet},
    hash::{DefaultHasher, Hash, Hasher},
    sync::Arc,
};
use ui::{
    AnyElement, App, ClickEvent, Context, ElementId, Hsla, ImageCacheError, ImageSource,
    InteractiveElement, IntoElement, MouseButton, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, TestSupportExt, Window,
    base::TestTextExt,
    component::text::{
        InlineElement, InlineRenderContext, MarkdownExtensions, MarkdownNode, MarkdownParseContext,
        MarkdownPlugin, TextView, markdown_ast::Node,
    },
    div,
};
use views_ir::NodeId;
use views_runtime::Frame;

pub(crate) use scan::Picture;
use scan::{html_as_text, pictures};

/// A Markdown body as last read: the body; the body as the text view reads it (its HTML made
/// text), or `None` when it is shown as plain text; the pictures that names; and where each
/// of its code blocks starts.
pub(crate) type ReadBody = (String, Option<SharedString>, Arc<[Picture]>, Arc<[usize]>);

use crate::{
    ViewPane,
    code_block::{CodeSpec, code_block, copier},
    style,
};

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

/// The name of the nodes that stand for HTML shown as text.
const RAW_HTML: &str = "raw-html";

/// HTML inside a sentence, shown as the text it is written as.
struct RawHtml;

impl MarkdownPlugin for RawHtml {
    fn name(&self) -> &str {
        RAW_HTML
    }

    fn parse(&self, node: &Node, _: &MarkdownParseContext<'_>) -> Option<MarkdownNode> {
        let Node::Html(h) = node else { return None };
        Some(MarkdownNode::new(RAW_HTML, ()).text(h.value.clone()))
    }

    fn render(&self, node: &MarkdownNode, _: &mut Window, _: &mut App) -> impl IntoElement {
        node.as_text().to_string()
    }

    fn render_inline(
        &self,
        _: &MarkdownNode,
        _: &InlineRenderContext,
        _: &mut Window,
        _: &mut App,
    ) -> Option<InlineElement> {
        // Drawn as the text of the sentence.
        None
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
        let (view_src, pics, fence_at) = match self.markdown.get(&key) {
            Some((src, view, pics, fences)) if *src == t => {
                (view.clone(), pics.clone(), fences.clone())
            }
            _ => {
                let view: Option<SharedString> = html_as_text(&t).map(Into::into);
                let (pics, fences) = view.as_deref().map(pictures).unwrap_or_default();
                let (pics, fences): (Arc<[Picture]>, Arc<[usize]>) = (pics.into(), fences.into());
                let read = (t.clone(), view.clone(), pics.clone(), fences.clone());
                self.markdown.insert(key, read);
                (view, pics, fences)
            }
        };
        // HTML the escaping could not settle: the whole body is shown as the text it is.
        let Some(view_src) = view_src else {
            self.note(id, frame, &t);
            let el = self.text_el(id, frame, 0, t, cx);
            return self
                .classed(div().w_full().child(el), class, cx)
                .into_any_element();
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
            .filter(|(_, g)| g.is_none())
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
        let pane = cx.entity().downgrade();
        let fences = self.eid_as("fence", id, frame);
        let f = frame.clone();
        let extensions = MarkdownExtensions::default()
            .plugin(Refused {
                at: Arc::new(held_back),
                muted: style::tokens(cx).muted_foreground,
            })
            .plugin(RawHtml)
            .block_parser(|node, _| match node {
                Node::Html(h) => Some(MarkdownNode::new(RAW_HTML, ()).text(h.value.clone())),
                _ => None,
            })
            .block_renderer(RAW_HTML, |node, _, _| {
                div().w_full().child(node.as_text().to_string())
            })
            .code_fence_renderer(move |fence, window, cx| {
                let spec = CodeSpec {
                    code: fence.code.clone(),
                    lang: fence.lang.as_ref().map(|l| l.trim().to_string()),
                    numbers: false,
                    wrap: false,
                };
                // Keyed by its place among the body's code blocks, so an edit above it keeps
                // the reader's choices with it.
                let nth = fence_at
                    .binary_search(&fence.offset)
                    .unwrap_or(fence.offset);
                let eid = ElementId::NamedInteger(fences.to_string().into(), nth as u64);
                code_block(eid, spec, copier(pane.clone(), id, f.clone()), window, cx)
            })
            .parser_revision(revision.finish());
        let pane = cx.entity().downgrade();
        // Like other text, a body in a `select-none` subtree is not selected.
        let view = TextView::markdown(self.eid(id, frame), view_src)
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
