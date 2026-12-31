// codechi:test rit
use super::rust_wrapper_method;
use crate::rust::types::rust_read_type;
use crate::rust::types::RustWrittenType;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::test_support::RustCaller;
use ::shared::EdgeKind;
use ::shared::ReferenceKind;

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_plain_value_has_no_wrapper_impl() {
    let p = RustCaller::new();
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &p.ctx,
        memo: &memo,
    };
    let r = p.at("take", ReferenceKind::Edge(EdgeKind::Calls), 7, 4);
    let read = rust_read_type(
        &RustWrittenType {
            text: "Thing".into(),
            file: r.file_path.clone(),
            ..Default::default()
        },
        &r,
        cx,
    );
    assert!(rust_wrapper_method(&read, "take", &r, cx, 0).is_none());
}
