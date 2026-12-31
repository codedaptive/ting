// codechi:test rit
use super::rust_node_offset::rust_node_offset;
use ::resolve_base::context::MemoryContext;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use ::resolve_base::test_support::node;
use ::shared::Language;
use ::shared::NodeKind;

#[test]
fn a_nodes_line_start_plus_its_column_when_no_source_is_available() {
    let ctx = MemoryContext::default();
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let mut n = node("f", NodeKind::Function, "f", "f", "a.rs", Language::Rust, 2);
    n.start_column = 4;
    assert_eq!(rust_node_offset(&n, &[0, 10, 20], cx), 14);
    n.start_line = 9;
    assert_eq!(rust_node_offset(&n, &[0, 10], cx), 4);
}

#[test]
fn a_nodes_utf16_column_is_converted_on_the_original_line() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.rs", "\n🦀Я fn f() {}\n");
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let mut n = node("f", NodeKind::Function, "f", "f", "a.rs", Language::Rust, 2);
    n.start_column = 4;
    assert_eq!(rust_node_offset(&n, &[0, 1], cx), 8);
}
