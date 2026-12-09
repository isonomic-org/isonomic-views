// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! A followed link and the pictures in a text body go through the host like the `open` action
//! and an `Image` do: the same requests, the same effects and the same diagnostics.

use std::{cell::RefCell, rc::Rc, sync::Arc};

use views_ir::{Doc, Limits, NodeId};
use views_runtime::{Effect, FixtureHost, Host, HostError, MemoryStore, Runtime};

const SRC: &str = r#"<View>
  <Link to="doc:1">Terms</Link>
  <Markdown>Body</Markdown>
</View>"#;

#[derive(Default)]
struct Refuses {
    opened: RefCell<Vec<String>>,
    images: RefCell<Vec<String>>,
}

impl Host for Refuses {
    fn open(&self, target: &str) -> Result<(), HostError> {
        self.opened.borrow_mut().push(target.into());
        Err(HostError::Denied(format!("opening '{target}'")))
    }

    fn image(&self, asset: &str) -> Result<Arc<[u8]>, HostError> {
        self.images.borrow_mut().push(asset.into());
        Err(HostError::Denied(format!("image '{asset}'")))
    }
}

fn rt(host: Rc<dyn Host>) -> Runtime {
    Runtime::new(
        Doc::parse(SRC, &Limits::default()),
        host,
        MemoryStore::handle(),
        Limits::default(),
    )
}

fn node(rt: &Runtime, tag: &str) -> NodeId {
    rt.doc()
        .preorder()
        .into_iter()
        .find(|id| rt.doc().nodes[id].tag == tag)
        .unwrap()
}

fn codes(rt: &Runtime) -> Vec<String> {
    rt.diagnostics().into_iter().map(|d| d.code).collect()
}

#[test]
fn a_refused_link_is_a_refused_open_with_its_warning() {
    let host = Rc::new(Refuses::default());
    let rt = rt(host.clone());
    let link = node(&rt, "Link");
    let eff = rt.open_link(link, "to", "doc:1");
    assert_eq!(host.opened.borrow().as_slice(), ["doc:1"]);
    assert!(matches!(
        &eff[..],
        [Effect::Host { request, ok: false, message: Some(m) }]
            if request == "open doc:1" && m.contains("did not allow")
    ));
    let d = rt.diagnostics();
    assert!(
        d.iter()
            .any(|d| d.code == "action" && d.node == Some(link) && d.message.contains("doc:1")),
        "{d:?}"
    );
}

#[test]
fn a_granted_link_clears_the_warning() {
    let host = Rc::new(FixtureHost::default());
    let rt = rt(host.clone());
    let link = node(&rt, "Link");
    let eff = rt.open_link(link, "to", "doc:1");
    assert!(matches!(&eff[..], [Effect::Host { ok: true, .. }]));
    assert_eq!(host.opened.borrow().as_slice(), ["doc:1"]);
    assert!(!codes(&rt).contains(&"action".to_string()));
    // Nothing to open is an error of the view, not a request.
    let eff = rt.open_link(link, "to", "  ");
    assert!(matches!(&eff[..], [Effect::Error(_)]));
    assert_eq!(host.opened.borrow().len(), 1);
}

#[test]
fn pictures_in_a_body_are_asked_by_name_like_an_image() {
    let host = Rc::new(Refuses::default());
    let rt = rt(host.clone());
    let md = node(&rt, "Markdown");
    let names = ["https://example.com/a.png", "private-map", "", "/etc/b.png"].map(String::from);
    let got = rt.text_images(md, &names);
    assert!(got.iter().all(Option::is_none));
    assert_eq!(
        host.images.borrow().as_slice(),
        ["private-map"],
        "a URL or a path never reaches the host"
    );
    let d: Vec<_> = rt
        .diagnostics()
        .into_iter()
        .filter(|d| d.node == Some(md))
        .collect();
    assert_eq!(d.len(), 1, "{d:?}");
    assert_eq!(d[0].code, "url-not-allowed");
    assert!(
        d[0].message.contains("(and 2 more images)"),
        "{}",
        d[0].message
    );
    // Asked once per name.
    rt.text_images(md, &names);
    assert_eq!(host.images.borrow().len(), 1);
}

#[test]
fn granted_pictures_come_back_and_leave_no_warning() {
    let host = Rc::new(FixtureHost::default().with_image("logo", vec![1u8, 2, 3]));
    let rt = rt(host);
    let md = node(&rt, "Markdown");
    let got = rt.text_images(md, &["missing".to_string()]);
    assert!(got[0].is_none());
    assert!(codes(&rt).contains(&"host-denied".to_string()));
    let got = rt.text_images(md, &[" logo ".to_string()]);
    let img = got[0].as_ref().expect("granted");
    assert_eq!(
        (img.name.as_str(), &img.bytes[..]),
        ("logo", &[1u8, 2, 3][..])
    );
    assert!(!codes(&rt).contains(&"host-denied".to_string()));
}
