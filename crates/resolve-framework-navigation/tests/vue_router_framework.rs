use resolve_framework_api::FrameworkResolver;
use ::resolve_context_memory::MemoryContext;
use ::resolve_base_model::test_support::uref;
use shared_model::fixtures::node;
use ::resolve_base_model::types::ResolvedBy;
use ::shared_model::{EdgeKind, Language, NodeKind, ReferenceKind};
use resolve_framework_navigation::VueRouterFramework;
use resolve_scope_data::RustMemo;

const FILE: &str = "src/router/index.ts";

const ROUTES: &str = "import { createRouter, createWebHistory } from 'vue-router'\nimport Home from '../views/Home.vue'\nimport Layout from '@/layout/Layout.vue'\n\nconst routes = [\n  { name: 'home', path: '/', component: Home },\n  { name: 'login', path: '/login', component: () => import('@/views/Login.vue') },\n  { name: 'profile', path: '/profile/:username', component: () => import('../views/Profile.vue') },\n  {\n    path: '/admin',\n    component: Layout,\n    redirect: '/admin/users',\n    children: [\n      { path: 'users', name: 'users', component: () => import('@/views/Users.vue') },\n    ],\n  },\n  { path: '*', component: Home },\n]\nexport default createRouter({ history: createWebHistory(), routes })";

fn project(view: &str) -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_file(FILE, ROUTES);
    ctx.add_file("src/views/Caller.vue", view);
    for (id, path, line) in [
        ("route:src/router/index.ts:6:/:vue", "/", 6),
        ("route:src/router/index.ts:7:/login:vue", "/login", 7),
        ("route:src/router/index.ts:8:/profile/:username:vue", "/profile/:username", 8),
        ("route:src/router/index.ts:14:/admin/users:vue", "/admin/users", 14),
    ] {
        ctx.add_node(node(id, NodeKind::Route, path, path, FILE, Language::Typescript, line));
    }
    for (name, file) in [("Home", "src/views/Home.vue"), ("Login", "src/views/Login.vue"), ("Profile", "src/views/Profile.vue"), ("Users", "src/views/Users.vue"), ("Layout", "src/layout/Layout.vue")] {
        ctx.add_file(file, "");
        ctx.add_node(node(name, NodeKind::Component, name, name, file, Language::Vue, 1));
    }
    ctx
}

fn nav(view: &str, name: &str) -> Option<::resolve_base_model::types::ResolvedRef> {
    let ctx = project(view);
    let mut reference = uref("caller", name, ReferenceKind::Edge(EdgeKind::Calls), "src/views/Caller.vue", Language::Vue, 1);
    reference.column = 0;
    VueRouterFramework::default().resolve(&reference, &ctx, &RustMemo::default())
}

#[test]
fn detects_each_vue_router_dependency_and_not_an_empty_project() {
    let framework = VueRouterFramework::default();
    assert_eq!(framework.detect(&MemoryContext::default()), Ok(false));
    for dependency in ["vue-router", "nuxt", "nuxt3"] {
        let mut ctx = MemoryContext::default();
        ctx.add_disk_file("package.json", &format!(r#"{{"dependencies":{{"{dependency}":"1"}}}}"#));
        assert_eq!(framework.detect(&ctx), Ok(true));
    }
}

#[test]
fn navigation_by_name_has_name_metadata() {
    let result = nav("router.push({ name: 'login' })", "router.push").unwrap();
    assert_eq!(result.target_node_id, "route:src/router/index.ts:7:/login:vue");
    assert_eq!(result.confidence, 0.95);
    assert_eq!(result.resolved_by, ResolvedBy::Framework);
    assert_eq!(result.edge_kind, Some(EdgeKind::Navigates));
    assert_eq!(result.metadata, serde_json::json!({"href":"login", "navMethod":"push", "by":"name"}).as_object().cloned());
}

#[test]
fn navigation_matches_dynamic_path_and_object_path() {
    let result = nav("router.push('/profile/alice')", "router.push").unwrap();
    assert_eq!(result.target_node_id, "route:src/router/index.ts:8:/profile/:username:vue");
    let result = nav("router.replace({ path: '/admin/users', query: { a: 1 } })", "router.replace").unwrap();
    assert_eq!(result.target_node_id, "route:src/router/index.ts:14:/admin/users:vue");
    assert_eq!(result.metadata, serde_json::json!({"href":"/admin/users", "navMethod":"replace"}).as_object().cloned());
}

#[test]
fn unknown_name_never_falls_back_to_path() {
    assert!(nav("router.push({ name: 'missing', path: '/' })", "router.push").is_none());
}

#[test]
fn conditional_navigation_keeps_the_other_target() {
    let result = nav("router.push(ok ? '/' : '/login')", "router.push").unwrap();
    assert_eq!(result.target_node_id, "route:src/router/index.ts:6:/:vue");
    assert_eq!(result.also_targets.len(), 1);
    assert_eq!(result.also_targets[0].target_node_id, "route:src/router/index.ts:7:/login:vue");
    assert_eq!(result.also_targets[0].metadata, serde_json::json!({"href":"/login", "navMethod":"push"}).as_object().cloned());
}

#[test]
fn local_const_navigation_resolves() {
    let ctx = project("const href = '/login'\nrouter.push(href)");
    let mut reference = uref("caller", "router.push", ReferenceKind::Edge(EdgeKind::Calls), "src/views/Caller.vue", Language::Vue, 2);
    reference.column = 0;
    let result = VueRouterFramework::default().resolve(&reference, &ctx, &RustMemo::default()).unwrap();
    assert_eq!(result.target_node_id, "route:src/router/index.ts:7:/login:vue");
}
