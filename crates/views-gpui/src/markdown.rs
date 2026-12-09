// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `<Markdown>`: a body of Markdown that stays behind the host like the rest of the view.
//! A link in it is opened by [`Host::open`](views_runtime::Host::open), exactly as the
//! `open(target)` action is, and by nothing else. A picture in it (`![alt](name)`, a
//! reference image or an HTML `<img>`) is asked of [`Host::image`](views_runtime::Host::image)
//! by name, exactly as an `<Image asset>` is: a URL or a path never reaches the host. The body
//! is drawn exactly as written; the text view gets the pictures it draws from the pane, which
//! hands it only bytes the host gave, so a refused picture is not loaded and nothing in a body
//! is ever fetched.

mod scan;

use std::{collections::HashMap, sync::Arc};
use ui::{
    AnyElement, ClickEvent, Context, ImageCacheError, ImageSource, IntoElement, MouseButton,
    ParentElement, Styled, component::text::TextView, div,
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
        let drawn: HashMap<String, Arc<ui::Image>> = pics
            .iter()
            .zip(granted)
            .filter_map(|(p, g)| Some((p.name.trim().to_string(), g?)))
            .collect();
        let pane = cx.entity().downgrade();
        // Like other text, a body in a `select-none` subtree is not selected.
        let view = TextView::markdown(self.eid(id, frame), t)
            .selectable(!self.no_select)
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
