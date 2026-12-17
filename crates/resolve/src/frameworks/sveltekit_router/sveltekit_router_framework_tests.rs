// codechi:test rit
use super::SveltekitRouterFramework;
use crate::frameworks::FrameworkResolver;
use crate::rust::RustMemo;
use super::test_support::project;
use ::resolve_base::test_support::uref;
use ::resolve_base::types::ResolvedBy;
use ::shared::{EdgeKind, Language, ReferenceKind};

fn reference(name: &str, line: u32, kind: ReferenceKind) -> ::resolve_base::types::UnresolvedRef {
    let mut r = uref("loader", name, kind, "src/routes/+page.server.js", Language::Javascript, line);
    r.column = 0;
    r
}

// Fork frameworks/sveltekit-router.ts:126-127.
#[test]
fn zut_resolver_name_is_sveltekit_router() {
    assert_eq!(SveltekitRouterFramework::default().name(), "sveltekit-router");
}

// Fork frameworks/sveltekit-router.ts:112-113,134-136.
#[test]
fn zut_claims_goto() {
    assert!(SveltekitRouterFramework::default().claims_reference("goto"));
}

// Fork frameworks/sveltekit-router.ts:112-113,134-136.
#[test]
fn zut_claims_redirect() {
    assert!(SveltekitRouterFramework::default().claims_reference("redirect"));
}

// Fork frameworks/sveltekit-router.ts:112-113,134-136.
#[test]
fn zut_does_not_claim_redirect_to() {
    assert!(!SveltekitRouterFramework::default().claims_reference("redirectTo"));
}

// Fork frameworks/sveltekit-router.ts:130-132; package-deps.ts:77-84.
#[test]
fn zut_detects_sveltekit_package_dependency() {
    assert_eq!(SveltekitRouterFramework::default().detect(&project("")), Ok(true));
}

// Fork frameworks/sveltekit-router.ts:144-180.
#[test]
fn zut_redirect_resolves_login_with_navigation_metadata() {
    let ctx = project("redirect(303, '/login')");
    let r = reference("redirect", 1, ReferenceKind::Edge(EdgeKind::Calls));
    let result = SveltekitRouterFramework::default().resolve(&r, &ctx, &RustMemo::default()).unwrap();
    assert_eq!(result.target_node_id, "route:src/routes/login/+page.svelte:/login:1");
    assert_eq!(result.confidence, 0.95);
    assert_eq!(result.edge_kind, Some(EdgeKind::Navigates));
    assert_eq!(result.resolved_by, ResolvedBy::Framework);
    assert_eq!(result.metadata, serde_json::json!({"href":"/login", "navMethod":"redirect"}).as_object().cloned());
}

// Fork frameworks/sveltekit-router.ts:144-180; nextjs.ts:188-201.
#[test]
fn zut_goto_ternary_produces_distinct_target_metadata() {
    let ctx = project("goto(cond ? '/a' : '/b')");
    let r = reference("goto", 1, ReferenceKind::Edge(EdgeKind::Calls));
    let result = SveltekitRouterFramework::default().resolve(&r, &ctx, &RustMemo::default()).unwrap();
    assert_eq!(result.target_node_id, "route:src/routes/a/+page.svelte:/a:1");
    assert_eq!(result.metadata, serde_json::json!({"href":"/a", "navMethod":"goto"}).as_object().cloned());
    assert_eq!(result.also_targets.len(), 1);
    assert_eq!(result.also_targets[0].target_node_id, "route:src/routes/b/+page.svelte:/b:1");
    assert_eq!(result.also_targets[0].metadata, serde_json::json!({"href":"/b", "navMethod":"goto"}).as_object().cloned());
}

// Fork frameworks/sveltekit-router.ts:144-146.
#[test]
fn zut_redirect_import_is_not_a_navigation_call() {
    let ctx = project("redirect(303, '/login')");
    let r = reference("redirect", 1, ReferenceKind::Edge(EdgeKind::Imports));
    assert!(SveltekitRouterFramework::default().resolve(&r, &ctx, &RustMemo::default()).is_none());
}

// Fork frameworks/sveltekit-router.ts:159-170.
#[test]
fn zut_unserved_path_does_not_resolve() {
    let ctx = project("goto('/missing')");
    let r = reference("goto", 1, ReferenceKind::Edge(EdgeKind::Calls));
    assert!(SveltekitRouterFramework::default().resolve(&r, &ctx, &RustMemo::default()).is_none());
}

// Fork frameworks/sveltekit-router.ts:154-165; expo-router.ts:481-513.
#[test]
fn zut_goto_follows_local_const() {
    let ctx = project("const href = '/a'\ngoto(href)");
    let r = reference("goto", 2, ReferenceKind::Edge(EdgeKind::Calls));
    let result = SveltekitRouterFramework::default().resolve(&r, &ctx, &RustMemo::default()).unwrap();
    assert_eq!(result.target_node_id, "route:src/routes/a/+page.svelte:/a:1");
    assert_eq!(result.metadata, serde_json::json!({"href":"/a", "navMethod":"goto"}).as_object().cloned());
}
