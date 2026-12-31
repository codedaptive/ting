// codechi:test rit
use super::VueRouterFramework;
use crate::frameworks::FrameworkResolver;
use crate::rust::RustMemo;
use ::resolve_base::{context::MemoryContext, test_support::{node, uref}, types::ResolvedBy};
use ::shared::{EdgeKind, Language, NodeKind, ReferenceKind};

// Fork vue-router.ts:405-555; fixture: named, lazy-import, layout-with-children and catch-all routes.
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

fn nav(view: &str, name: &str) -> Option<::resolve_base::types::ResolvedRef> {
    let ctx = project(view);
    let mut reference = uref("caller", name, ReferenceKind::Edge(EdgeKind::Calls), "src/views/Caller.vue", Language::Vue, 1);
    reference.column = 0;
    VueRouterFramework::default().resolve(&reference, &ctx, &RustMemo::default())
}

#[test]
fn zut_identity_languages_and_reference_claims() {
    let framework = VueRouterFramework::default();
    assert_eq!(framework.name(), "vue-router");
    assert_eq!(framework.languages(), Some(&[Language::Typescript, Language::Javascript, Language::Vue][..]));
    for name in ["router.push", "this.$router.replace", "navigateTo", "import:@/a#A", "layout:A"] { assert!(framework.claims_reference(name)); }
    for name in ["push", "items.push", "replace"] { assert!(!framework.claims_reference(name)); }
}

#[test]
fn zut_detects_each_vue_router_dependency_and_not_an_empty_project() {
    let framework = VueRouterFramework::default();
    assert_eq!(framework.detect(&MemoryContext::default()), Ok(false));
    for dependency in ["vue-router", "nuxt", "nuxt3"] {
        let mut ctx = MemoryContext::default();
        ctx.add_disk_file("package.json", &format!(r#"{{"dependencies":{{"{dependency}":"1"}}}}"#));
        assert_eq!(framework.detect(&ctx), Ok(true));
    }
}

#[test]
fn zut_navigation_by_name_has_name_metadata() {
    let result = nav("router.push({ name: 'login' })", "router.push").unwrap();
    assert_eq!(result.target_node_id, "route:src/router/index.ts:7:/login:vue");
    assert_eq!(result.confidence, 0.95);
    assert_eq!(result.resolved_by, ResolvedBy::Framework);
    assert_eq!(result.edge_kind, Some(EdgeKind::Navigates));
    assert_eq!(result.metadata, serde_json::json!({"href":"login", "navMethod":"push", "by":"name"}).as_object().cloned());
}

#[test]
fn zut_navigation_matches_dynamic_path_and_object_path() {
    let result = nav("router.push('/profile/alice')", "router.push").unwrap();
    assert_eq!(result.target_node_id, "route:src/router/index.ts:8:/profile/:username:vue");
    let result = nav("router.replace({ path: '/admin/users', query: { a: 1 } })", "router.replace").unwrap();
    assert_eq!(result.target_node_id, "route:src/router/index.ts:14:/admin/users:vue");
    assert_eq!(result.metadata, serde_json::json!({"href":"/admin/users", "navMethod":"replace"}).as_object().cloned());
}

#[test]
fn zut_unknown_name_never_falls_back_to_path() {
    assert!(nav("router.push({ name: 'missing', path: '/' })", "router.push").is_none());
}

#[test]
fn zut_conditional_navigation_keeps_the_other_target() {
    let result = nav("router.push(ok ? '/' : '/login')", "router.push").unwrap();
    assert_eq!(result.target_node_id, "route:src/router/index.ts:6:/:vue");
    assert_eq!(result.also_targets.len(), 1);
    assert_eq!(result.also_targets[0].target_node_id, "route:src/router/index.ts:7:/login:vue");
    assert_eq!(result.also_targets[0].metadata, serde_json::json!({"href":"/login", "navMethod":"push"}).as_object().cloned());
}

#[test]
fn zut_local_const_navigation_resolves() {
    let ctx = project("const href = '/login'\nrouter.push(href)");
    let mut reference = uref("caller", "router.push", ReferenceKind::Edge(EdgeKind::Calls), "src/views/Caller.vue", Language::Vue, 2);
    reference.column = 0;
    let result = VueRouterFramework::default().resolve(&reference, &ctx, &RustMemo::default()).unwrap();
    assert_eq!(result.target_node_id, "route:src/router/index.ts:7:/login:vue");
}

// Fork vue-router.ts:529 and expo-router.ts:369-400 retain only the string arm.
#[test]
fn zut_fork_bug_conditional_vue_path_object_arm_is_dropped() {
    let result = nav("router.push(ok ? { path: '/login' } : '/')", "router.push").unwrap();
    assert_eq!(result.target_node_id, "route:src/router/index.ts:6:/:vue");
    assert!(result.also_targets.is_empty());
}

/// The correct answer for the fork bug above: both arms are retained in source order.
#[test]
#[ignore = "fork bug (conditional Vue path object arm is dropped, vue-router.ts:529 at 4fdda779): correct answer"]
fn zut_correct_conditional_vue_path_object_keeps_both_arms() {
    let result = nav("router.push(ok ? { path: '/login' } : '/')", "router.push").unwrap();
    assert_eq!(result.target_node_id, "route:src/router/index.ts:7:/login:vue");
    assert_eq!(result.also_targets.len(), 1);
    assert_eq!(result.also_targets[0].target_node_id, "route:src/router/index.ts:6:/:vue");
}

fn local_object_destination() -> Option<::resolve_base::types::ResolvedRef> {
    let ctx = project("const dest = { path: '/login' }\nrouter.push(dest)");
    let mut reference = uref("caller", "router.push", ReferenceKind::Edge(EdgeKind::Calls), "src/views/Caller.vue", Language::Vue, 2);
    reference.column = 0;
    VueRouterFramework::default().resolve(&reference, &ctx, &RustMemo::default())
}

// Fork vue-router.ts:529-533 and expo-router.ts:481-511 read only pathname in a local object.
#[test]
fn zut_fork_bug_local_vue_path_object_does_not_resolve() {
    assert!(local_object_destination().is_none());
}

/// The correct answer for the fork bug above: the local Vue path object reaches login.
#[test]
#[ignore = "fork bug (local Vue path object is unreadable, vue-router.ts:529-533 at 4fdda779): correct answer"]
fn zut_correct_local_vue_path_object_resolves() {
    assert_eq!(local_object_destination().map(|r| r.target_node_id), Some("route:src/router/index.ts:7:/login:vue".into()));
}

// Each `extract` reads the clock once and stamps every node with that value as `updated_at`.
#[cfg(test)]
mod integration {
    use super::*;

    #[test]
    fn zit_extract_stamps_every_node_with_the_same_clock_time() {
        use std::time::{SystemTime, UNIX_EPOCH};
        let before = i64::try_from(SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis()).unwrap();
        let result = VueRouterFramework::default().extract(FILE, ROUTES);
        let after = i64::try_from(SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis()).unwrap();
        assert_eq!(result.nodes.len(), 4);
        let timestamp = result.nodes[0].updated_at;
        assert!(before <= timestamp && timestamp <= after);
        for node in result.nodes {
            assert_eq!(node.updated_at, timestamp);
        }
    }

    #[test]
    fn zit_extracts_only_addressable_routes_and_their_component_references() {
        let result = VueRouterFramework::default().extract(FILE, ROUTES);
        let ids: Vec<_> = result.nodes.iter().map(|n| n.id.as_str()).collect();
        assert_eq!(ids, ["route:src/router/index.ts:6:/:vue", "route:src/router/index.ts:7:/login:vue", "route:src/router/index.ts:8:/profile/:username:vue", "route:src/router/index.ts:14:/admin/users:vue"]);
        for (node, path) in result.nodes.iter().zip(["/", "/login", "/profile/:username", "/admin/users"]) {
            assert_eq!(node.kind, NodeKind::Route);
            assert_eq!(node.name, path);
            assert_eq!(node.qualified_name, format!("src/router/index.ts::route:{path}"));
            assert_eq!(node.language, Language::Typescript);
        }
        let refs: Vec<_> = result.references.iter().map(|r| (r.reference_name.as_str(), r.reference_kind, r.candidates.clone())).collect();
        assert_eq!(refs, [
            ("Home", ReferenceKind::Edge(EdgeKind::Calls), Some(vec!["Home".into()])),
            ("import:@/views/Login.vue#Login", ReferenceKind::Edge(EdgeKind::Calls), Some(vec!["Login".into()])),
            ("import:../views/Profile.vue#Profile", ReferenceKind::Edge(EdgeKind::Calls), Some(vec!["Profile".into()])),
            ("import:@/views/Users.vue#Users", ReferenceKind::Edge(EdgeKind::Calls), Some(vec!["Users".into()])),
            ("layout:Layout", ReferenceKind::Edge(EdgeKind::References), None),
        ]);
    }

    #[test]
    fn zit_extract_language_follows_the_file_extension() {
        for (file, lang) in [("router.vue", Language::Vue), ("router.ts", Language::Typescript), ("router.mts", Language::Typescript), ("router.cts", Language::Typescript), ("router.js", Language::Javascript)] {
            let result = VueRouterFramework::default().extract(file, "const routes = [{ path: '/', component: Home }]");
            assert_eq!(result.nodes[0].language, lang);
        }
    }

    #[test]
    fn zit_component_and_layout_references_resolve_to_vue_nodes() {
        let framework = VueRouterFramework::default();
        let ctx = project("");
        let extracted = framework.extract(FILE, ROUTES);
        assert_eq!(extracted.references.len(), 5);
        for (reference, target) in extracted.references.iter().zip(["Home", "Login", "Profile", "Users", "Layout"]) {
            let result = framework.resolve(reference, &ctx, &RustMemo::default()).unwrap();
            assert_eq!(result.target_node_id, target);
            assert_eq!(result.confidence, 0.95);
            assert_eq!(result.resolved_by, ResolvedBy::Framework);
            if target == "Layout" { assert_eq!(result.metadata, serde_json::json!({"layout":true}).as_object().cloned()); }
        }
    }
}
