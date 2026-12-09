// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

use std::{cell::Cell, rc::Rc, sync::Arc};

use views_ir::{Doc, Limits, NodeId};
use views_runtime::{
    DenyAll, Frame, Host, HostError, MAX_IMAGE_BYTES, MemoryStore, Runtime, is_location,
};

const SRC: &str = r#"<View version="0.1" local={{ pick: "cover", bad: "https://example.com/a.png" }}>
  <Image asset="cover" alt="Cover" />
  <Image asset={local.pick} alt="Cover again" />
  <Image asset="missing" alt="Missing" />
  <Image asset={local.bad} alt="By address" />
  <Image asset="huge" alt="Too large" />
  <Image alt="No asset" />
</View>"#;

#[derive(Default)]
struct Counting {
    asked: Cell<usize>,
}

impl Host for Counting {
    fn image(&self, asset: &str) -> Result<Arc<[u8]>, HostError> {
        self.asked.set(self.asked.get() + 1);
        match asset {
            "cover" => Ok(Arc::from(&b"bytes"[..])),
            "huge" => Ok(Arc::from(vec![0u8; MAX_IMAGE_BYTES + 1])),
            _ => Err(HostError::Denied(format!("image '{asset}'"))),
        }
    }
}

fn images(rt: &Runtime) -> Vec<NodeId> {
    let doc = rt.doc();
    doc.preorder()
        .into_iter()
        .filter(|id| doc.nodes[id].is("Image"))
        .collect()
}

fn runtime(host: Rc<dyn Host>) -> Runtime {
    Runtime::new(
        Doc::parse(SRC, &Limits::default()),
        host,
        MemoryStore::handle(),
        Limits::default(),
    )
}

#[test]
fn the_default_host_gives_no_image() {
    let rt = runtime(Rc::new(DenyAll));
    let f = Frame::root();
    let ids = images(&rt);
    assert!(rt.image(ids[0], "asset", &f).is_err());
    let d = rt.diagnostics();
    assert_eq!(d.len(), 1);
    assert_eq!(d[0].code, "host-denied");
}

#[test]
fn the_host_is_asked_once_for_each_name() {
    let host = Rc::new(Counting::default());
    let rt = runtime(host.clone());
    let f = Frame::root();
    let ids = images(&rt);
    for _ in 0..3 {
        let got = rt.image(ids[0], "asset", &f).unwrap().unwrap();
        assert_eq!(
            (got.name.as_str(), &got.bytes[..]),
            ("cover", &b"bytes"[..])
        );
        assert!(rt.image(ids[1], "asset", &f).unwrap().is_some());
        assert!(rt.image(ids[2], "asset", &f).is_err());
    }
    assert_eq!(host.asked.get(), 2, "cover and missing, once each");
    assert_eq!(rt.image(ids[5], "asset", &f), Ok(None));
    assert_eq!(host.asked.get(), 2);
    rt.forget_images();
    assert!(rt.image(ids[0], "asset", &f).is_ok());
    assert_eq!(host.asked.get(), 3);
}

#[test]
fn a_computed_address_never_reaches_the_host() {
    let host = Rc::new(Counting::default());
    let rt = runtime(host.clone());
    let f = Frame::root();
    let ids = images(&rt);
    assert!(rt.image(ids[3], "asset", &f).is_err());
    assert_eq!(host.asked.get(), 0);
    assert_eq!(rt.diagnostics()[0].code, "url-not-allowed");
    assert!(matches!(
        rt.image(ids[4], "asset", &f),
        Err(HostError::Failed(_))
    ));
    for bad in [
        "http://a/b.png",
        "/etc/passwd",
        "../x.png",
        "./x.png",
        "C:\\x.png",
        "data:image/png;base64,AAAA",
        "www.example.com/a.png",
        " file://x ",
        "HTTPS://A/B.PNG",
        "Data:image/png;base64,AAAA",
        "file:x.png",
        "mailto:a@b.c",
        "blob:abc",
        "javascript:x",
        "C:/x.png",
        "d:",
        "~/x.png",
    ] {
        assert!(is_location(bad), "{bad}");
    }
    for ok in [
        "cover",
        "team/ada",
        "photo 2",
        "logo.png",
        "icon:home",
        "ab:c",
    ] {
        assert!(!is_location(ok), "{ok}");
    }
}
