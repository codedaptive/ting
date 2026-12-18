// codechi:test rit
//! Sibling unit tests of `rust_has_body`: a trait method with a default body has one; a bare signature has none.

use super::rust_has_body::rust_has_body;
use ::resolve_base::context::ResolutionContext;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::test_support::rust_project;

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_provided_method_has_a_body_and_a_required_one_has_none() {
    let src = "pub trait Shape {\n    fn open(&self) -> u8 {\n        1\n    }\n    fn close(&self) -> u8;\n}\n";
    let ctx = rust_project(&[("src/lib.rs", src)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let method = |name: &str| {
        ctx.get_nodes_in_file("src/lib.rs")
            .into_iter()
            .find(|n| n.name == name)
            .expect("the trait method")
    };
    assert!(rust_has_body(&method("open"), cx));
    assert!(!rust_has_body(&method("close"), cx));
}
