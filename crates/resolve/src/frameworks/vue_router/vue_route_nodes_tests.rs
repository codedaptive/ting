// codechi:test rit
use super::vue_route_nodes::vue_route_nodes;
use ::resolve_base::{context::MemoryContext, test_support::node};
use ::shared::{Language, NodeKind};

// Fork vue-router.ts:232-249,254.
#[test]
fn zut_only_vue_config_routes_with_absolute_paths_are_selected() {
    let file = "src/router/index.ts";
    let mut ctx = MemoryContext::default();
    ctx.add_file(file, "");
    ctx.add_node(node("route:src/router/index.ts:2:/:vue", NodeKind::Route, "/", "/", file, Language::Typescript, 2));
    ctx.add_node(node("other-route", NodeKind::Route, "/other", "/other", file, Language::Typescript, 3));
    ctx.add_node(node("route:src/router/index.ts:4:relative:vue", NodeKind::Route, "relative", "relative", file, Language::Typescript, 4));
    let nodes = vue_route_nodes(&ctx);
    assert_eq!(nodes.len(), 1);
    assert_eq!(nodes[0].id, "route:src/router/index.ts:2:/:vue");
}
