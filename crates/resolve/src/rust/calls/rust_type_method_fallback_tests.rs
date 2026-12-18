// codechi:test rit
use super::rust_type_method_fallback;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::test_support::rust_project;
use ::resolve_base::test_support::source_ref;
use ::shared::EdgeKind;
use ::shared::ReferenceKind;
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn an_inherent_alias_impl_precedes_the_provided_method_stage() {
    let src = "pub struct Value;\npub type Alias = Value;\nimpl Alias {\n pub fn get(&self) {}\n}\nfn f() { here(); }";
    let ctx = rust_project(&[("src/lib.rs", src)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let r = source_ref(
        src,
        "here()",
        "get",
        "f",
        "src/lib.rs",
        ReferenceKind::Edge(EdgeKind::Calls),
    );
    let found = rust_type_method_fallback("Value", &[], "get", &r, cx, 0)
        .flatten()
        .unwrap();
    assert_eq!(found.confidence, 0.85);
    assert!(
        rust_type_method_fallback("Value", &[], "missing", &r, cx, 0)
            .flatten()
            .is_none()
    );
}
