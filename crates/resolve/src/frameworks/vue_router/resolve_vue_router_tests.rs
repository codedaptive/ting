// codechi:test rit
use super::{resolve_vue_router::resolve_vue_router, VueRouterFramework};
use ::resolve_base::{context::MemoryContext, test_support::{node, uref}, types::ResolvedBy};
use ::shared::{EdgeKind, Language, NodeKind, ReferenceKind};

// Fork vue-router.ts:481-499.
#[test]
fn zut_route_layout_reference_resolves_with_layout_metadata() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("layout", NodeKind::Component, "Layout", "Layout", "src/layout/Layout.vue", Language::Vue, 1));
    let r = uref("route:src/router.ts:1:/:vue", "layout:Layout", ReferenceKind::Edge(EdgeKind::References), "src/router.ts", Language::Typescript, 1);
    let result = resolve_vue_router(&r, &ctx, &VueRouterFramework::default()).unwrap();
    assert_eq!(result.target_node_id, "layout");
    assert_eq!(result.confidence, 0.95);
    assert_eq!(result.resolved_by, ResolvedBy::Framework);
    assert_eq!(result.metadata, serde_json::json!({"layout":true}).as_object().cloned());
}
