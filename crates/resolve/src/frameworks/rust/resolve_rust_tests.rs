// codechi:test rit
use super::resolve_rust::resolve_rust;
use ::resolve_base::context::MemoryContext;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use ::resolve_base::test_support::node;
use ::resolve_base::test_support::uref;
use ::resolve_base::types::ResolvedBy;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;
use ::shared::ReferenceKind;

#[test]
fn handler_service_and_pascalcase_branches_keep_their_scores_and_kinds() {
    let mut ctx = MemoryContext::default();
    for (name, kind) in [("handle_x", NodeKind::Function), ("UserService", NodeKind::Trait), ("User", NodeKind::Struct), ("User2", NodeKind::Struct)] {
        ctx.add_node(node(name, kind, name, name, "src/lib.rs", Language::Rust, 1));
    }
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    for (name, confidence) in [("handle_x", 0.8), ("UserService", 0.8), ("User", 0.7)] {
        let r = uref("caller", name, ReferenceKind::Edge(EdgeKind::References), "src/lib.rs", Language::Rust, 20);
        let found = resolve_rust(&r, cx).unwrap();
        assert_eq!(found.target_node_id, name);
        assert_eq!(found.confidence, confidence);
        assert_eq!(found.resolved_by, ResolvedBy::Framework);
    }
    let r = uref("caller", "User2", ReferenceKind::Edge(EdgeKind::References), "src/lib.rs", Language::Rust, 20);
    assert!(resolve_rust(&r, cx).is_none());
}
