// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Image assets in the runtime: asset names that change, asking again after a refusal, and
//! pictures refused by a limit before any decoder sees them.

use std::{cell::RefCell, collections::BTreeMap, rc::Rc, sync::Arc};

use views_expr::Value;
use views_ir::{Doc, Limits, NodeId};
use views_runtime::{Frame, Host, HostError, MAX_IMAGE_PIXELS, MemoryStore, Runtime};

/// A host that grants the names in `granted` and records every name it is asked for.
#[derive(Default)]
struct Asked {
    granted: RefCell<BTreeMap<String, Arc<[u8]>>>,
    names: RefCell<Vec<String>>,
}

impl Asked {
    fn granting(names: &[&str]) -> Rc<Asked> {
        let host = Asked::default();
        for n in names {
            host.grant(n, b"bytes");
        }
        Rc::new(host)
    }

    fn grant(&self, name: &str, bytes: &[u8]) {
        self.granted
            .borrow_mut()
            .insert(name.to_string(), Arc::from(bytes));
    }

    fn asked(&self) -> Vec<String> {
        self.names.borrow().clone()
    }
}

impl Host for Asked {
    fn image(&self, asset: &str) -> Result<Arc<[u8]>, HostError> {
        self.names.borrow_mut().push(asset.to_string());
        self.granted
            .borrow()
            .get(asset)
            .cloned()
            .ok_or_else(|| HostError::Denied(format!("image '{asset}'")))
    }
}

fn runtime(src: &str, host: Rc<dyn Host>) -> Runtime {
    Runtime::new(
        Doc::parse(src, &Limits::default()),
        host,
        MemoryStore::handle(),
        Limits::default(),
    )
}

fn images(rt: &Runtime) -> Vec<NodeId> {
    let doc = rt.doc();
    doc.preorder()
        .into_iter()
        .filter(|id| doc.nodes[id].is("Image"))
        .collect()
}

fn codes(rt: &Runtime) -> Vec<String> {
    rt.diagnostics().into_iter().map(|d| d.code).collect()
}

/// The names below are given to a view one by one through `local.pick`.
fn ask_by_state(names: &[&str]) -> (Rc<Asked>, Vec<Vec<String>>) {
    let list = names
        .iter()
        .map(|n| format!("{n:?}"))
        .collect::<Vec<_>>()
        .join(", ");
    let src = format!(
        r#"<View version="0.1" local={{{{ names: [{list}], i: 0 }}}}>
  <Image asset={{local.names[local.i]}} alt="Computed" />
</View>"#
    );
    let host = Asked::granting(&[]);
    let rt = runtime(&src, host.clone());
    let f = Frame::root();
    let id = images(&rt)[0];
    let mut per = Vec::new();
    for i in 0..names.len() {
        rt.set(&["local".into(), "i".into()], Value::Num(i as f64))
            .unwrap();
        let _ = rt.image(id, "asset", &f);
        per.push(codes(&rt));
    }
    (host, per)
}

/// Given an asset name chosen by state that switches between `a` and `b` a
/// hundred times, when the picture is asked for after each switch, then the host is asked
/// once for `a` and once for `b`.
#[test]
fn switching_names_by_state_asks_once_per_name() {
    let names: Vec<&str> = (0..100)
        .map(|i| if i % 2 == 0 { "a" } else { "b" })
        .collect();
    let (host, _) = ask_by_state(&names);
    assert_eq!(host.asked(), ["a", "b"]);
}

/// Given an asset the host denies, when the host grants it later, then the
/// view keeps the denial until `forget_images`, after which one new request is granted and
/// the `host-denied` diagnostic is gone.
#[test]
fn a_later_grant_shows_after_forget_images() {
    let src = r#"<View version="0.1"><Image asset="late" alt="Late" /></View>"#;
    let host = Asked::granting(&[]);
    let rt = runtime(src, host.clone());
    let f = Frame::root();
    let id = images(&rt)[0];
    assert!(rt.image(id, "asset", &f).is_err());
    host.grant("late", b"bytes");
    assert!(rt.image(id, "asset", &f).is_err(), "the denial is kept");
    assert_eq!(codes(&rt), ["host-denied"]);
    rt.forget_images();
    assert!(rt.image(id, "asset", &f).unwrap().is_some());
    assert!(codes(&rt).is_empty());
    assert_eq!(host.asked(), ["late", "late"]);
}

/// Given an asset name by state that goes from a URL to a denied name to a
/// granted name to empty, when the picture is asked for after each change, then the node
/// carries `url-not-allowed`, then `host-denied`, then nothing, then nothing: a diagnostic
/// never outlives the name that caused it.
#[test]
fn a_diagnostic_follows_the_current_name() {
    let src = r#"<View version="0.1" local={{ names: ["https://x/a.png", "secret", "cover", ""], i: 0 }}>
  <Image asset={local.names[local.i]} alt="Computed" />
</View>"#;
    let host = Asked::granting(&["cover"]);
    let rt = runtime(src, host.clone());
    let f = Frame::root();
    let id = images(&rt)[0];
    let mut seen = Vec::new();
    for i in 0..4 {
        rt.set(&["local".into(), "i".into()], Value::Num(i as f64))
            .unwrap();
        let _ = rt.image(id, "asset", &f);
        seen.push(codes(&rt));
    }
    assert_eq!(
        seen,
        [
            vec!["url-not-allowed".to_string()],
            vec!["host-denied".to_string()],
            vec![],
            vec![]
        ]
    );
    assert_eq!(host.asked(), ["secret", "cover"]);
}

/// A PNG header that declares `w` by `h` pixels, and nothing after it.
fn png(w: u32, h: u32) -> Vec<u8> {
    let mut b = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
    b.extend_from_slice(&w.to_be_bytes());
    b.extend_from_slice(&h.to_be_bytes());
    b.extend_from_slice(&[8, 6, 0, 0, 0, 0, 0, 0, 0]);
    b
}

/// Given pictures whose header declares more pixels than the budget, and a GIF and a WebP
/// that end before their last block, when each is asked for, then each is refused with a
/// `limit-image` diagnostic that says why, and the host is asked once per name however many
/// frames ask.
#[test]
fn pictures_over_a_limit_are_refused_before_decoding() {
    let src = r#"<View version="0.1">
  <Image asset="huge" alt="Huge" />
  <Image asset="cut-gif" alt="Cut" />
  <Image asset="cut-webp" alt="Cut" />
  <Image asset="edge" alt="Edge" />
</View>"#;
    let host = Asked::granting(&[]);
    host.grant("huge", &png(20_000, 20_000));
    host.grant("cut-gif", b"GIF89a\x01\0\x01\0\x80\0\0\0\0\0");
    let mut webp = b"RIFF\xff\0\0\0WEBPVP8 ".to_vec();
    webp.extend_from_slice(&[0; 8]);
    host.grant("cut-webp", &webp);
    let side = (MAX_IMAGE_PIXELS as f64).sqrt() as u32;
    host.grant("edge", &png(side, side));
    let rt = runtime(src, host.clone());
    let f = Frame::root();
    let ids = images(&rt);
    for _ in 0..5 {
        for id in &ids[..3] {
            assert!(rt.image(*id, "asset", &f).is_err());
        }
        assert!(rt.image(ids[3], "asset", &f).unwrap().is_some());
    }
    assert_eq!(host.asked(), ["huge", "cut-gif", "cut-webp", "edge"]);
    let d = rt.diagnostics();
    assert_eq!(codes(&rt), ["limit-image"; 3]);
    assert!(d[0].message.contains("20000 by 20000"), "{}", d[0].message);
    assert!(d[1].message.contains("GIF"), "{}", d[1].message);
    assert!(d[2].message.contains("WebP"), "{}", d[2].message);
}

/// Given an SVG that points at a file and at an address, when it is asked for, then the
/// bytes handed on keep its own shapes but not the outside references.
#[test]
fn an_svg_keeps_only_its_own_bytes() {
    let src = r#"<View version="0.1"><Image asset="logo" alt="Logo" /></View>"#;
    let host = Asked::granting(&[]);
    host.grant(
        "logo",
        br#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink"><image href="file:///etc/secret.png"/><image xlink:href="https://example.com/a.png"/><rect width="4" height="4"/></svg>"#,
    );
    let rt = runtime(src, host);
    let id = images(&rt)[0];
    let got = rt.image(id, "asset", &Frame::root()).unwrap().unwrap();
    let text = String::from_utf8_lossy(&got.bytes);
    assert!(!text.contains("file:"), "{text}");
    assert!(!text.contains("example.com"), "{text}");
    assert!(text.contains("<rect"), "{text}");
}

/// Given one granted picture, one denied and one over the pixel budget, when the host then
/// grants the denied one and the runtime forgets its refusals, then only the denied name is
/// asked again: the granted one is kept and the one over a limit stays refused.
#[test]
fn forgetting_refusals_asks_again_only_for_denied_names() {
    let src = r#"<View version="0.1">
  <Image asset="ok" alt="Ok" />
  <Image asset="late" alt="Late" />
  <Image asset="huge" alt="Huge" />
</View>"#;
    let host = Asked::granting(&["ok"]);
    host.grant("huge", &png(20_000, 20_000));
    let rt = runtime(src, host.clone());
    let f = Frame::root();
    let ids = images(&rt);
    let ask = |rt: &Runtime| {
        ids.iter()
            .map(|id| rt.image(*id, "asset", &f).is_ok())
            .collect::<Vec<_>>()
    };
    assert_eq!(ask(&rt), [true, false, false]);
    host.grant("late", b"bytes");
    assert!(rt.forget_refused_images());
    assert_eq!(ask(&rt), [true, true, false]);
    assert_eq!(host.asked(), ["ok", "late", "huge", "late"]);
    assert_eq!(codes(&rt), ["limit-image"]);
    assert!(!rt.forget_refused_images(), "nothing left the host refused");
}
