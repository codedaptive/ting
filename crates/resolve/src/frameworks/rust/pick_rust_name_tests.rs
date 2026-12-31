// codechi:test rit
use super::pick_rust_name::pick_rust_name;
use ::resolve_base::context::MemoryContext;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use ::resolve_base::test_support::node;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;
use ::shared::ReferenceKind;

#[test]
fn inheritance_cannot_pick_itself_even_when_it_is_the_first_same_file_node() {
    let mut ctx = MemoryContext::default();
    for id in ["self", "other"] {
        ctx.add_node(node(id, NodeKind::Trait, "UserService", "UserService", "src/lib.rs", Language::Rust, 1));
    }
    let r = uref("self", "UserService", ReferenceKind::Edge(EdgeKind::Implements), "src/lib.rs", Language::Rust, 20);
    assert_eq!(pick_rust_name(&r, &[NodeKind::Trait], &[], RustCx { ctx: &ctx, memo: &RustMemo::default() }), Some("other".into()));
}
