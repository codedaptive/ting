// codechi:test rit
use super::{rust_read_kind, RustTypeKind, RustWrittenType};
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::test_support::RustCaller;
use ::shared::EdgeKind;
use ::shared::ReferenceKind;

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn primitives_and_trait_objects_have_distinct_lookup_kinds() {
    let p = RustCaller::new();
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &p.ctx,
        memo: &memo,
    };
    let r = p.at("take", ReferenceKind::Edge(EdgeKind::Calls), 7, 4);
    let written = RustWrittenType {
        text: "u8".into(),
        file: r.file_path.clone(),
        ..Default::default()
    };
    assert!(
        matches!(rust_read_kind("u8", &written, &r, cx), RustTypeKind::Outside(n) if n == "u8")
    );
    assert!(
        matches!(rust_read_kind("dyn Store + Send", &written, &r, cx), RustTypeKind::Traits(ts) if ts == ["Store"])
    );
}
