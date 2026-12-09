// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `Markdown` and `Link` stay behind the host: a link is opened by `Host::open` and nothing
//! else, a refused open says so as a refused `open` action does, and a picture in a Markdown
//! body is asked of the host by name like an `Image`, never fetched.
//!
//! Like `live.rs`, this file has its own `main`: the UI platform must be created on the main
//! thread.

mod runner;

use std::{cell::RefCell, rc::Rc, sync::Arc};

use ui::{
    AnyWindowHandle, AppContext, Bounds, Entity, HeadlessAppContext, WindowBounds, WindowOptions,
    assets::AllAssets, point, px, size, test::TestWindowExt,
};
use views_gpui::{Effect, Host, HostError, Limits, MemoryStore, ViewEvent, ViewPane};

/// A host that refuses everything and writes down what it was asked.
#[derive(Default)]
struct Refuses {
    opened: RefCell<Vec<String>>,
    images: RefCell<Vec<String>>,
}

impl Host for Refuses {
    fn open(&self, target: &str) -> Result<(), HostError> {
        self.opened.borrow_mut().push(target.to_string());
        Err(HostError::Denied(format!("opening '{target}'")))
    }

    fn image(&self, asset: &str) -> Result<Arc<[u8]>, HostError> {
        self.images.borrow_mut().push(asset.to_string());
        Err(HostError::Denied(format!("image '{asset}'")))
    }
}

struct Shown {
    cx: HeadlessAppContext,
    h: AnyWindowHandle,
    pane: Entity<ViewPane>,
    events: Rc<RefCell<Vec<Effect>>>,
}

impl Shown {
    fn new(src: &str, host: Rc<dyn Host>) -> Shown {
        let mut cx = HeadlessAppContext::with_platform(
            ui::platform::current_platform(true).text_system(),
            Arc::new(AllAssets),
            ui::platform::current_headless_renderer,
        );
        cx.update(ui::init);
        let events: Rc<RefCell<Vec<Effect>>> = Rc::default();
        let seen = events.clone();
        let made: Rc<RefCell<Option<Entity<ViewPane>>>> = Rc::default();
        let out = made.clone();
        let src = src.to_string();
        let (h, _) = cx
            .update(|cx| {
                cx.set_reduce_motion(true);
                ui::open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(Bounds {
                            origin: Default::default(),
                            size: size(px(720.), px(600.)),
                        })),
                        focus: false,
                        show: false,
                        ..Default::default()
                    },
                    cx,
                    move |_, cx| {
                        let pane = cx.new(|_| {
                            ViewPane::with_host(
                                &src,
                                host,
                                MemoryStore::handle(),
                                Limits::default(),
                            )
                        });
                        cx.subscribe(&pane, move |_, e: &ViewEvent, _| {
                            let ViewEvent::Acted(effects) = e else { return };
                            seen.borrow_mut().extend(effects.iter().cloned());
                        })
                        .detach();
                        *out.borrow_mut() = Some(pane.clone());
                        pane
                    },
                )
            })
            .expect("window");
        let pane = made.borrow().clone().expect("pane");
        let mut s = Shown {
            cx,
            h,
            pane,
            events,
        };
        s.frames();
        s
    }

    fn frames(&mut self) {
        for _ in 0..3 {
            self.cx
                .update_window(self.h, |_, window, cx| window.render_frame(cx))
                .expect("frame");
            self.cx.run_until_parked();
        }
    }

    /// Click down the left of the first line until `done` says the click landed.
    fn click_first_line(&mut self, done: impl Fn() -> bool) {
        for y in (14..60).step_by(2) {
            let at = point(px(40.), px(y as f32));
            self.cx
                .update_window(self.h, |_, window, cx| window.drag(at, at, cx))
                .expect("click");
            self.frames();
            if done() {
                return;
            }
        }
    }

    fn shown(&mut self, tag: &str) -> String {
        let pane = self.pane.clone();
        self.cx.update(|cx| {
            let p = pane.read(cx);
            p.find(tag)
                .and_then(|id| p.shown(id))
                .unwrap_or_default()
                .to_string()
        })
    }

    fn codes(&mut self) -> Vec<(String, String)> {
        let pane = self.pane.clone();
        self.cx.update(|cx| {
            pane.read(cx)
                .diagnostics()
                .into_iter()
                .map(|d| (d.code, d.message))
                .collect()
        })
    }
}

/// The refusal a press on a link left: the event the app hears and the warning on the node.
fn refused_open(s: &mut Shown, target: &str) {
    let request = format!("open {target}");
    assert!(
        s.events
            .borrow()
            .iter()
            .any(|e| matches!(e, Effect::Host { request: r, ok: false, .. } if *r == request)),
        "the app hears that the open was refused: {:?}",
        s.events.borrow()
    );
    let codes = s.codes();
    assert!(
        codes
            .iter()
            .any(|(c, m)| c == "action" && m.contains("did not allow") && m.contains(target)),
        "a refused open is a warning on the node: {codes:?}"
    );
}

fn a_markdown_link_is_opened_by_the_host_and_nothing_else() {
    const SRC: &str = r#"<View version="0.1">
  <Markdown>[Read the terms of the agreement before you sign anything at all, please](doc:9)</Markdown>
</View>"#;
    let host = Rc::new(Refuses::default());
    let mut s = Shown::new(SRC, host.clone());
    let probe = host.clone();
    s.click_first_line(move || !probe.opened.borrow().is_empty());
    assert_eq!(
        host.opened.borrow().as_slice(),
        ["doc:9"],
        "the press reached the host, once"
    );
    refused_open(&mut s, "doc:9");
}

fn a_refused_link_says_so_like_a_refused_open() {
    const SRC: &str = r#"<View version="0.1">
  <Link to="doc:4">Read the terms of the agreement before you sign</Link>
</View>"#;
    let host = Rc::new(Refuses::default());
    let mut s = Shown::new(SRC, host.clone());
    let probe = host.clone();
    s.click_first_line(move || !probe.opened.borrow().is_empty());
    assert_eq!(host.opened.borrow().as_slice(), ["doc:4"]);
    refused_open(&mut s, "doc:4");
}

fn markdown_pictures_are_asked_of_the_host_by_name_and_never_fetched() {
    const SRC: &str = r#"<View version="0.1">
  <Markdown>{"A ![Harbour](https://example.com/harbour.png) and ![Map][m] and <img src='file:///etc/logo.png' alt='Logo'>.\n\n[m]: private-map"}</Markdown>
</View>"#;
    let host = Rc::new(Refuses::default());
    let mut s = Shown::new(SRC, host.clone());
    assert_eq!(
        host.images.borrow().as_slice(),
        ["private-map"],
        "only a name reaches the host; a URL or a path never does"
    );
    let body = s.shown("Markdown");
    assert!(
        body.starts_with("A Harbour and Map and Logo."),
        "refused pictures are drawn as their alt text, so there is no picture to load: {body}"
    );
    assert!(!body.contains("http") && !body.contains("<img"), "{body}");
    let codes = s.codes();
    assert!(
        codes
            .iter()
            .any(|(c, m)| c == "url-not-allowed" && m.contains("2 more")),
        "{codes:?}"
    );
}

fn a_markdown_picture_the_host_grants_is_drawn_from_its_bytes() {
    const SRC: &str = r#"<View version="0.1">
  <Markdown>Before ![Harbour](harbour) after</Markdown>
</View>"#;
    let host = Rc::new(views_gpui::fixtures::host());
    let mut s = Shown::new(SRC, host);
    assert_eq!(s.shown("Markdown"), "Before ![Harbour](harbour) after");
    let codes = s.codes();
    assert!(
        !codes
            .iter()
            .any(|(c, _)| c == "host-denied" || c == "url-not-allowed"),
        "{codes:?}"
    );
}

fn main() {
    runner::run(
        "markdown",
        &[
            (
                "a_markdown_link_is_opened_by_the_host_and_nothing_else",
                a_markdown_link_is_opened_by_the_host_and_nothing_else,
            ),
            (
                "a_refused_link_says_so_like_a_refused_open",
                a_refused_link_says_so_like_a_refused_open,
            ),
            (
                "markdown_pictures_are_asked_of_the_host_by_name_and_never_fetched",
                markdown_pictures_are_asked_of_the_host_by_name_and_never_fetched,
            ),
            (
                "a_markdown_picture_the_host_grants_is_drawn_from_its_bytes",
                a_markdown_picture_the_host_grants_is_drawn_from_its_bytes,
            ),
        ],
    );
}
