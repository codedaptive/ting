// codechi:test rit
use super::{cached_vue_table::cached_vue_table, VueRouterFramework};
use ::resolve_base::{context::MemoryContext, test_support::node};
use ::shared::{Language, NodeKind};

// Fork vue-router.ts:251-256,274-290.
#[test]
fn zut_cache_rebuilds_when_the_route_nodes_change() {
    let file = "src/router/index.ts";
    let mut ctx = MemoryContext::default();
    ctx.add_file(file, "const routes = [{ name: 'home', path: '/', component: Home }, { name: 'login', path: '/login', component: Login }]");
    ctx.add_node(node("route:src/router/index.ts:1:/:vue", NodeKind::Route, "/", "/", file, Language::Typescript, 1));
    let framework = VueRouterFramework::default();
    assert!(cached_vue_table(&framework, &ctx).1.by_name[""].contains_key("home"));
    ctx.add_node(node("route:src/router/index.ts:1:/login:vue", NodeKind::Route, "/login", "/login", file, Language::Typescript, 1));
    assert_eq!(cached_vue_table(&framework, &ctx).1.by_name[""]["login"].id, "route:src/router/index.ts:1:/login:vue");
}
