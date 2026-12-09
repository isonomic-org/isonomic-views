use std::rc::Rc;
use views_ir::{Artifact, Limits};
use views_runtime::{DenyAll, MemoryStore, Runtime};
#[test]
fn probe() {
    let src = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/host-demo/src/orders.view")).unwrap().replace("len(data.orders) == 0", "len(data.orders) ==");
    let art = Artifact::create(&src, Limits::default());
    for d in views_catalog::validate_artifact(&art) { println!("CAT {} {:?} {}", d.code, d.node, d.message); }
    let rt = Runtime::new(art.doc().clone(), Rc::new(DenyAll), MemoryStore::handle(), Limits::default());
    // evaluate everything once
    for id in rt.doc().preorder() { for p in rt.doc().nodes[&id].bindings.keys() { let _ = rt.eval(id, p, &views_runtime::Frame::root()); } }
    for d in rt.diagnostics() { println!("RT {} {:?} {}", d.code, d.node, d.message); }
}
