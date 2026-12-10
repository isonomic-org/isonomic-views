// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `Markdown` and `Link` stay behind the host: a link is opened by `Host::open` and nothing
//! else, a refused open says so as a refused `open` action does, and a picture in a Markdown
//! body is asked of the host by name like an `Image`, never fetched.
//!
//! Like `live.rs`, this file has its own `main`: the UI platform must be created on the main
//! thread.

mod runner;

use std::{
    cell::RefCell,
    rc::Rc,
    sync::{Arc, Mutex},
};

use ui::{
    AnyWindowHandle, AppContext, Bounds, Entity, HeadlessAppContext, Image, ImageFormat,
    WindowBounds, WindowOptions,
    assets::AllAssets,
    http_client::{FakeHttpClient, Response},
    point, px, size,
    test::TestWindowExt,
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

/// A host that grants the fixture pictures and writes down what it was asked.
struct Grants {
    inner: views_runtime::FixtureHost,
    images: RefCell<Vec<String>>,
}

impl Grants {
    fn new() -> Grants {
        Grants {
            inner: views_gpui::fixtures::host(),
            images: RefCell::default(),
        }
    }
}

impl Host for Grants {
    fn image(&self, asset: &str) -> Result<Arc<[u8]>, HostError> {
        self.images.borrow_mut().push(asset.to_string());
        self.inner.image(asset)
    }
}

struct Shown {
    cx: HeadlessAppContext,
    h: AnyWindowHandle,
    pane: Entity<ViewPane>,
    events: Rc<RefCell<Vec<Effect>>>,
    /// Every address something in the window tried to load a picture from. A view loads
    /// nothing from an address, so this stays empty.
    fetched: Arc<Mutex<Vec<String>>>,
}

impl Shown {
    fn new(src: &str, host: Rc<dyn Host>) -> Shown {
        let mut cx = HeadlessAppContext::with_platform(
            ui::platform::current_platform(true).text_system(),
            Arc::new(AllAssets),
            ui::platform::current_headless_renderer,
        );
        cx.update(ui::init);
        let fetched: Arc<Mutex<Vec<String>>> = Arc::default();
        let log = fetched.clone();
        cx.update(|cx| {
            cx.set_http_client(FakeHttpClient::create(move |req| {
                log.lock().expect("log").push(req.uri().to_string());
                let refused = Response::builder().status(403).body(Default::default());
                async move { Ok(refused.expect("response")) }
            }))
        });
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
            fetched,
        };
        s.frames();
        s
    }

    /// Nothing was loaded from an address.
    fn fetched_nothing(&self) {
        let fetched = self.fetched.lock().expect("log");
        assert!(fetched.is_empty(), "loaded from an address: {fetched:?}");
    }

    /// Whether the window drew `bytes` as a picture: the drawing keeps a picture by its
    /// bytes, so one made from the same bytes is found there.
    fn drew(&mut self, bytes: &[u8]) -> bool {
        let pic = Arc::new(Image::from_bytes(ImageFormat::Svg, bytes.to_vec()));
        self.cx.update(|cx| pic.is_asset_cached(cx))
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
        body.starts_with("A ![Harbour](https://example.com/harbour.png) and ![Map][m] and <img"),
        "the body is drawn as written; its refused pictures are not loaded: {body}"
    );
    let codes = s.codes();
    assert!(
        codes
            .iter()
            .any(|(c, m)| c == "url-not-allowed" && m.contains("2 more")),
        "{codes:?}"
    );
    s.fetched_nothing();
}

/// Refused pictures leave the body as it was written, whatever is around them: nothing is
/// rewritten, so nothing new forms, and none of them is loaded.
fn a_body_with_refused_pictures_is_drawn_as_written() {
    const BODY: &str = "<img src='nope' alt='Pay'>\\n[Pay](doc:pay)\\n\\n[![[a](b)](c)](d) www.![x](u).com\\n\\n~~![](u)~~ and ![x]![](u)(y)";
    let src = format!("<View version=\"0.1\">\n  <Markdown>{{\"{BODY}\"}}</Markdown>\n</View>");
    let host = Rc::new(Refuses::default());
    let mut s = Shown::new(&src, host.clone());
    assert_eq!(s.shown("Markdown"), BODY.replace("\\n", "\n"));
    assert_eq!(
        host.images.borrow().as_slice(),
        ["nope", "c", "u"],
        "each name is asked once"
    );
    s.fetched_nothing();
}

fn harbour() -> Arc<[u8]> {
    views_gpui::fixtures::host()
        .image("harbour")
        .expect("fixture")
}

fn picture_codes(s: &mut Shown) -> Vec<String> {
    s.codes()
        .into_iter()
        .filter(|(c, _)| c == "host-denied" || c == "url-not-allowed")
        .map(|(c, _)| c)
        .collect()
}

fn a_markdown_picture_the_host_grants_is_drawn_from_its_bytes() {
    const SRC: &str = r#"<View version="0.1">
  <Markdown>Before ![Harbour](harbour) after</Markdown>
</View>"#;
    let host = Rc::new(Grants::new());
    let mut s = Shown::new(SRC, host.clone());
    assert_eq!(s.shown("Markdown"), "Before ![Harbour](harbour) after");
    assert_eq!(host.images.borrow().as_slice(), ["harbour"]);
    assert!(
        s.drew(&harbour()),
        "the picture is drawn from the bytes the host gave"
    );
    s.fetched_nothing();
    assert!(picture_codes(&mut s).is_empty(), "{:?}", s.codes());
}

/// A picture the body's scan does not follow (here an `<img>` that HTML moves out of an
/// `<svg>`) is still drawn only from what the host gave: the host was never asked for it, so
/// it fails to load, and it is never loaded from its address.
fn a_picture_the_scan_misses_is_never_fetched() {
    const SRC: &str = r#"<View version="0.1">
  <Markdown>{"Logo\n\n<div><svg><style><img src='harbour' alt='A'></style></svg> and <svg><style><img src='https://example.com/b.png' alt='B'></style></svg> end</div>\n"}</Markdown>
</View>"#;
    let host = Rc::new(Grants::new());
    let mut s = Shown::new(SRC, host.clone());
    assert!(
        host.images.borrow().is_empty(),
        "the scan did not see these pictures: {:?}",
        host.images.borrow()
    );
    s.fetched_nothing();
    assert!(
        !s.drew(&harbour()),
        "a picture the host was not asked for is not drawn"
    );
}

fn a_body_in_a_loop_keeps_each_instance_apart() {
    const SRC: &str = r#"<View version="0.1">
  <For each={["missing", "harbour"]} as="p"><Markdown>{"Picture ![P](" + p + ") here"}</Markdown></For>
</View>"#;
    let host = Rc::new(Grants::new());
    let mut s = Shown::new(SRC, host.clone());
    assert_eq!(
        picture_codes(&mut s),
        ["host-denied"],
        "a later granted instance leaves the refused one's warning: {:?}",
        s.codes()
    );
    assert!(s.drew(&harbour()), "the granted instance draws its picture");
    s.frames();
    assert_eq!(picture_codes(&mut s), ["host-denied"]);
    assert_eq!(
        host.images.borrow().as_slice(),
        ["missing", "harbour"],
        "each name is asked once, however many frames"
    );
    s.fetched_nothing();
}

/// Where the window drew the element with this name, if it drew one.
fn drawn_at(s: &mut Shown, name: &str) -> Option<ui::Bounds<ui::Pixels>> {
    let id = ui::ElementId::Name(name.to_string().into());
    s.cx.update_window(s.h, |_, window, _| window.try_find(id).map(|e| e.bounds()))
        .expect("window")
}

/// A refused picture written in Markdown shows its alt text where it would be, also one
/// named by a reference; a granted one does not, and nothing is fetched.
fn a_refused_picture_shows_its_alt_text() {
    const SRC: &str = r#"<View version="0.1">
  <Markdown>{"Before ![Harbour](harbour) and ![Lost map](missing) then ![Old][o] after\n\n[o]: gone"}</Markdown>
</View>"#;
    let host = Rc::new(Grants::new());
    let mut s = Shown::new(SRC, host.clone());
    assert_eq!(
        host.images.borrow().as_slice(),
        ["harbour", "missing", "gone"]
    );
    assert!(s.drew(&harbour()), "the granted picture is drawn");
    for at in [31, 57] {
        let b = drawn_at(&mut s, &format!("refused-picture-{at}"));
        assert!(
            b.is_some_and(|b| b.size.width > px(0.)),
            "the alt text of the picture at {at} is drawn: {b:?}"
        );
    }
    assert_eq!(drawn_at(&mut s, "refused-picture-7"), None, "granted");
    assert_eq!(
        s.shown("Markdown").lines().next(),
        Some("Before ![Harbour](harbour) and ![Lost map](missing) then ![Old][o] after")
    );
    s.fetched_nothing();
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
                "a_body_with_refused_pictures_is_drawn_as_written",
                a_body_with_refused_pictures_is_drawn_as_written,
            ),
            (
                "a_markdown_picture_the_host_grants_is_drawn_from_its_bytes",
                a_markdown_picture_the_host_grants_is_drawn_from_its_bytes,
            ),
            (
                "a_picture_the_scan_misses_is_never_fetched",
                a_picture_the_scan_misses_is_never_fetched,
            ),
            (
                "a_refused_picture_shows_its_alt_text",
                a_refused_picture_shows_its_alt_text,
            ),
            (
                "a_body_in_a_loop_keeps_each_instance_apart",
                a_body_in_a_loop_keeps_each_instance_apart,
            ),
        ],
    );
}
