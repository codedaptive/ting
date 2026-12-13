mod support;
use resolve_framework_api::FrameworkResolver;
use ::resolve_base_model::test_support::uref;
use ::resolve_base_model::types::ResolvedBy;
use ::shared_model::{EdgeKind, Language, ReferenceKind};
use resolve_framework_sveltekit_router::SveltekitRouterFramework;
use resolve_scope_data::RustMemo;
use support::project;

fn reference(name: &str, line: u32, kind: ReferenceKind) -> ::resolve_base_model::types::UnresolvedRef {
    let mut r = uref("loader", name, kind, "src/routes/+page.server.js", Language::Javascript, line);
    r.column = 0;
    r
}

#[test]
fn redirect_resolves_login_with_navigation_metadata() {
    let ctx = project("redirect(303, '/login')");
    let r = reference("redirect", 1, ReferenceKind::Edge(EdgeKind::Calls));
    let result = SveltekitRouterFramework::default().resolve(&r, &ctx, &RustMemo::default()).unwrap();
    assert_eq!(result.target_node_id, "route:src/routes/login/+page.svelte:/login:1");
    assert_eq!(result.confidence, 0.95);
    assert_eq!(result.edge_kind, Some(EdgeKind::Navigates));
    assert_eq!(result.resolved_by, ResolvedBy::Framework);
    assert_eq!(result.metadata, serde_json::json!({"href":"/login", "navMethod":"redirect"}).as_object().cloned());
}

#[test]
fn goto_ternary_produces_distinct_target_metadata() {
    let ctx = project("goto(cond ? '/a' : '/b')");
    let r = reference("goto", 1, ReferenceKind::Edge(EdgeKind::Calls));
    let result = SveltekitRouterFramework::default().resolve(&r, &ctx, &RustMemo::default()).unwrap();
    assert_eq!(result.target_node_id, "route:src/routes/a/+page.svelte:/a:1");
    assert_eq!(result.metadata, serde_json::json!({"href":"/a", "navMethod":"goto"}).as_object().cloned());
    assert_eq!(result.also_targets.len(), 1);
    assert_eq!(result.also_targets[0].target_node_id, "route:src/routes/b/+page.svelte:/b:1");
    assert_eq!(result.also_targets[0].metadata, serde_json::json!({"href":"/b", "navMethod":"goto"}).as_object().cloned());
}

#[test]
fn redirect_import_is_not_a_navigation_call() {
    let ctx = project("redirect(303, '/login')");
    let r = reference("redirect", 1, ReferenceKind::Edge(EdgeKind::Imports));
    assert!(SveltekitRouterFramework::default().resolve(&r, &ctx, &RustMemo::default()).is_none());
}

#[test]
fn unserved_path_does_not_resolve() {
    let ctx = project("goto('/missing')");
    let r = reference("goto", 1, ReferenceKind::Edge(EdgeKind::Calls));
    assert!(SveltekitRouterFramework::default().resolve(&r, &ctx, &RustMemo::default()).is_none());
}

#[test]
fn goto_follows_local_const() {
    let ctx = project("const href = '/a'\ngoto(href)");
    let r = reference("goto", 2, ReferenceKind::Edge(EdgeKind::Calls));
    let result = SveltekitRouterFramework::default().resolve(&r, &ctx, &RustMemo::default()).unwrap();
    assert_eq!(result.target_node_id, "route:src/routes/a/+page.svelte:/a:1");
    assert_eq!(result.metadata, serde_json::json!({"href":"/a", "navMethod":"goto"}).as_object().cloned());
}
