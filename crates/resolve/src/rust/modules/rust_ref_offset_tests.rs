// codechi:test rit
use super::rust_ref_offset::rust_ref_offset;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::test_support::sample_rust_project;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::ReferenceKind;

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_references_line_start_plus_its_column() {
    let ctx = sample_rust_project();
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let mut r = uref(
        "f",
        "take",
        ReferenceKind::Edge(EdgeKind::Calls),
        "src/caller.rs",
        Language::Rust,
        2,
    );
    r.column = 4;
    assert_eq!(rust_ref_offset(&r, cx), 27);
}

#[test]
fn a_references_utf16_column_is_converted_before_scope_lookup() {
    let mut ctx = ::resolve_base::context::MemoryContext::default();
    ctx.add_file("a.rs", "\"🦀Я\" take();\n");
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let mut r = uref(
        "f",
        "take",
        ReferenceKind::Edge(EdgeKind::Calls),
        "a.rs",
        Language::Rust,
        1,
    );
    r.column = 6;
    assert_eq!(rust_ref_offset(&r, cx), 9);
}
