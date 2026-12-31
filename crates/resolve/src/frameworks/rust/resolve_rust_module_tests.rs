// codechi:test rit
use super::resolve_rust_module::resolve_rust_module;
use ::resolve_base::context::MemoryContext;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use ::resolve_base::test_support::node;
use ::shared::Language;
use ::shared::NodeKind;

#[test]
fn existing_empty_file_does_not_hide_a_later_module_node() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("src/net.rs", "");
    ctx.add_disk_file("src/net/mod.rs", "");
    ctx.add_node(node("first", NodeKind::Function, "f", "f", "src/net/mod.rs", Language::Rust, 1));
    ctx.add_node(node("module", NodeKind::Module, "net", "net", "src/net/mod.rs", Language::Rust, 2));
    assert_eq!(resolve_rust_module("net", RustCx { ctx: &ctx, memo: &RustMemo::default() }), Some(("module".into(), false)));
}
