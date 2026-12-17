// codechi:test rit
use super::{resolve_vue_navigation::resolve_vue_navigation, VueRouterFramework};
use ::resolve_base::{context::MemoryContext, test_support::{node, uref}};
use ::shared::{EdgeKind, Language, NodeKind, ReferenceKind};

// Fork vue-router.ts:501-525.
#[test]
fn zut_named_navigation_resolves_to_the_matching_route() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/router/index.ts", "const routes = [{ name: 'login', path: '/login', component: Login }]");
    ctx.add_file("src/views/Home.vue", "router.push({ name: 'login' })");
    ctx.add_node(node("route:src/router/index.ts:1:/login:vue", NodeKind::Route, "/login", "/login", "src/router/index.ts", Language::Typescript, 1));
    let mut r = uref("home", "router.push", ReferenceKind::Edge(EdgeKind::Calls), "src/views/Home.vue", Language::Vue, 1);
    r.column = 0;
    let result = resolve_vue_navigation(&r, &ctx, &VueRouterFramework::default()).unwrap();
    assert_eq!(result.target_node_id, "route:src/router/index.ts:1:/login:vue");
    assert_eq!(result.edge_kind, Some(EdgeKind::Navigates));
    assert_eq!(result.metadata, serde_json::json!({"href":"login", "navMethod":"push", "by":"name"}).as_object().cloned());
}
