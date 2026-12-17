// codechi:test rit
use super::vue_route_table_of::vue_route_table_of;
use ::resolve_base::{context::MemoryContext, test_support::node};
use ::shared::{Language, NodeKind};

// Fork vue-router.ts:253-290.
#[test]
fn zut_table_reads_route_names_from_their_config_file() {
    let file = "src/router/index.ts";
    let mut ctx = MemoryContext::default();
    ctx.add_file(file, "const routes = [{ name: 'login', path: '/login', component: Login }]");
    let route = node("route:src/router/index.ts:1:/login:vue", NodeKind::Route, "/login", "/login", file, Language::Typescript, 1);
    let table = vue_route_table_of(&[route], &ctx);
    assert_eq!(table.by_name[""]["login"].id, "route:src/router/index.ts:1:/login:vue");
    assert_eq!(table.routes.by_root.iter().count(), 1);
}

fn same_path_table() -> super::vue_route_table::VueRouteTable {
    let file = "src/router/index.ts";
    let mut ctx = MemoryContext::default();
    ctx.add_file(file, "const routes = [\n{ name: 'first', path: '/same', component: First },\n{ name: 'second', path: '/same', component: Second }\n]");
    let first = node("route:src/router/index.ts:2:/same:vue", NodeKind::Route, "/same", "/same", file, Language::Typescript, 2);
    let second = node("route:src/router/index.ts:3:/same:vue", NodeKind::Route, "/same", "/same", file, Language::Typescript, 3);
    vue_route_table_of(&[first, second], &ctx)
}

// Fork vue-router.ts:280-285: the last node at a path supplies both names.
#[test]
fn zut_fork_bug_same_path_names_both_bind_to_last_node() {
    let table = same_path_table();
    assert_eq!(table.by_name[""]["first"].id, "route:src/router/index.ts:3:/same:vue");
    assert_eq!(table.by_name[""]["second"].id, "route:src/router/index.ts:3:/same:vue");
}

/// The correct answer for the fork bug above: each name identifies its own declaration's node.
#[test]
#[ignore = "fork bug (same-path names use the last node, vue-router.ts:280-285 at 4fdda779): correct answer"]
fn zut_correct_same_path_names_bind_to_their_own_nodes() {
    let table = same_path_table();
    assert_eq!(table.by_name[""]["first"].id, "route:src/router/index.ts:2:/same:vue");
    assert_eq!(table.by_name[""]["second"].id, "route:src/router/index.ts:3:/same:vue");
}
