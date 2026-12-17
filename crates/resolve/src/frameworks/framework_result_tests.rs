// codechi:test rit
use super::{
    framework_result::framework_result,
    test_support::{reference, target},
};
use ::resolve_base::context::MemoryContext;
use ::resolve_base::types::ResolvedBy;
use ::shared::NodeKind;

#[test]
fn convention_result_preserves_the_original_and_requested_confidence() {
    let mut ctx = MemoryContext::default();
    let node = target("HomeView", NodeKind::Struct, "App/Views/Home.swift");
    ctx.add_node(node.clone());
    let original = reference("HomeView");
    let result =
        framework_result(&original, &ctx, &[NodeKind::Struct], &["/Views/"], 0.85).unwrap();
    assert_eq!(result.original, original);
    assert_eq!(result.target_node_id, node.id);
    assert_eq!(result.confidence, 0.85);
    assert_eq!(result.resolved_by, ResolvedBy::Framework);
}
