use resolve_framework_api::FrameworkResolver;
use ::resolve_context_memory::MemoryContext;
use ::resolve_base_model::test_support::uref;
use shared_model::fixtures::node;
use ::resolve_base_model::types::ResolvedBy;
use ::shared_model::{EdgeKind, Language, NodeKind, ReferenceKind};
use resolve_framework_svelte::SvelteFramework;
use resolve_scope_data::RustMemo;

#[test]
fn a_non_route_file_extracts_nothing() {
    let extracted = SvelteFramework.extract("src/App.svelte", "<script>let count = 1;</script>");
    assert!(extracted.nodes.is_empty());
    assert!(extracted.references.is_empty());
    assert!(extracted.failures.is_empty());
}

#[test]
fn page_extracts_one_route_without_references_or_failures() {
    let extracted = SvelteFramework.extract("src/routes/login/+page.svelte", "");
    assert_eq!(extracted.nodes.len(), 1);
    assert_eq!(extracted.nodes[0].id, "route:src/routes/login/+page.svelte:/login:1");
    assert!(extracted.references.is_empty());
    assert!(extracted.failures.is_empty());
}

#[test]
fn app_stores_import_resolves_to_the_source_file() {
    let reference = uref("file:src/routes/+page.svelte", "$app/stores", ReferenceKind::Edge(EdgeKind::Imports), "src/routes/+page.svelte", Language::Svelte, 1);
    let result = SvelteFramework.resolve(&reference, &MemoryContext::default(), &RustMemo::default());
    assert!(result.is_some(), "the $app/stores import should resolve");
    let result = result.unwrap();
    assert_eq!(result.target_node_id, "file:src/routes/+page.svelte");
    assert_eq!(result.confidence, 1.0);
    assert_eq!(result.resolved_by, ResolvedBy::Framework);
}

#[test]
fn resolve_delegates_to_lib_alias_resolution() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/lib/api.js", "");
    ctx.add_node(node("api-file", NodeKind::File, "api", "api", "src/lib/api.js", Language::Javascript, 1));
    let reference = uref("caller", "$lib/api", ReferenceKind::Edge(EdgeKind::Imports), "src/routes/+page.server.js", Language::Javascript, 1);
    let result = SvelteFramework.resolve(&reference, &ctx, &RustMemo::default()).unwrap();
    assert_eq!(result.target_node_id, "api-file");
    assert_eq!(result.confidence, 0.9);
    assert_eq!(result.resolved_by, ResolvedBy::Framework);
}
