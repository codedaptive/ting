// codechi:test rit
use super::resolve_svelte_lib_alias::resolve_svelte_lib_alias;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::resolve_base::types::{ResolvedBy, UnresolvedRef};
use ::shared::{EdgeKind, Language, NodeKind, ReferenceKind};

fn import(name: &str) -> UnresolvedRef {
    uref("caller", name, ReferenceKind::Edge(EdgeKind::Imports), "src/routes/+page.server.js", Language::Javascript, 1)
}

fn add_target(ctx: &mut MemoryContext, path: &str, id: &str) {
    ctx.add_file(path, "");
    ctx.add_node(node(id, NodeKind::File, id, id, path, Language::Javascript, 1));
}

// Fork src/resolution/frameworks/svelte.ts:105-124.
#[test]
fn javascript_import_selects_first_node_with_framework_confidence() {
    let mut ctx = MemoryContext::default();
    add_target(&mut ctx, "src/lib/api.js", "file-node");
    ctx.add_node(node("later", NodeKind::Function, "api", "api", "src/lib/api.js", Language::Javascript, 2));
    let reference = import("$lib/api");
    let answer = resolve_svelte_lib_alias(&reference, &ctx).unwrap();
    assert_eq!(answer.original, reference);
    assert_eq!(answer.target_node_id, "file-node");
    assert_eq!(answer.confidence, 0.9);
    assert_eq!(answer.resolved_by, ResolvedBy::Framework);
}

// Fork src/resolution/frameworks/svelte.ts:110-115.
#[test]
fn typescript_suffix_precedes_javascript() {
    let mut ctx = MemoryContext::default();
    add_target(&mut ctx, "src/lib/x.ts", "typescript");
    add_target(&mut ctx, "src/lib/x.js", "javascript");
    assert_eq!(resolve_svelte_lib_alias(&import("$lib/x"), &ctx).unwrap().target_node_id, "typescript");
}

// Fork src/resolution/frameworks/svelte.ts:110-115.
#[test]
fn exact_svelte_path_precedes_suffixed_candidates() {
    let mut ctx = MemoryContext::default();
    add_target(&mut ctx, "src/lib/C.svelte", "component");
    add_target(&mut ctx, "src/lib/C.svelte.ts", "typescript");
    assert_eq!(resolve_svelte_lib_alias(&import("$lib/C.svelte"), &ctx).unwrap().target_node_id, "component");
}

// Fork src/resolution/frameworks/svelte.ts:110-115.
#[test]
fn directory_resolves_to_index_typescript() {
    let mut ctx = MemoryContext::default();
    add_target(&mut ctx, "src/lib/dir/index.ts", "index-ts");
    add_target(&mut ctx, "src/lib/dir/index.js", "index-js");
    assert_eq!(resolve_svelte_lib_alias(&import("$lib/dir"), &ctx).unwrap().target_node_id, "index-ts");
}

// Fork src/resolution/frameworks/svelte.ts:110-115.
#[test]
fn svelte_suffix_is_tried_before_directory_index() {
    let mut ctx = MemoryContext::default();
    add_target(&mut ctx, "src/lib/C.svelte", "component");
    add_target(&mut ctx, "src/lib/C/index.ts", "index");
    assert_eq!(resolve_svelte_lib_alias(&import("$lib/C"), &ctx).unwrap().target_node_id, "component");
}

// Fork src/resolution/frameworks/svelte.ts:110-115.
#[test]
fn directory_index_javascript_is_the_last_candidate() {
    let mut ctx = MemoryContext::default();
    add_target(&mut ctx, "src/lib/dir/index.js", "index-js");
    assert_eq!(resolve_svelte_lib_alias(&import("$lib/dir"), &ctx).unwrap().target_node_id, "index-js");
}

// Fork src/resolution/frameworks/svelte.ts:113-115.
#[test]
fn existing_file_without_nodes_is_skipped() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/lib/x.ts", "");
    add_target(&mut ctx, "src/lib/x.js", "javascript");
    assert_eq!(resolve_svelte_lib_alias(&import("$lib/x"), &ctx).unwrap().target_node_id, "javascript");
}

// Fork src/resolution/frameworks/svelte.ts:105-109; only the $lib alias is this unit's contract.
#[test]
fn other_import_spellings_are_not_lib_aliases() {
    let mut ctx = MemoryContext::default();
    add_target(&mut ctx, "src/lib/api.js", "api");
    for name in ["$app/stores", "$env/static/public", "./api", "api"] {
        assert!(resolve_svelte_lib_alias(&import(name), &ctx).is_none(), "{name}");
    }
}

// Fork src/resolution/frameworks/svelte.ts:105-106.
#[test]
fn call_named_lib_alias_is_not_an_import() {
    let mut ctx = MemoryContext::default();
    add_target(&mut ctx, "src/lib/api.js", "api");
    let reference = uref("caller", "$lib/api", ReferenceKind::Edge(EdgeKind::Calls), "src/routes/+page.server.js", Language::Javascript, 1);
    assert!(resolve_svelte_lib_alias(&reference, &ctx).is_none());
}

// Fork src/resolution/frameworks/svelte.ts:110-124.
#[test]
fn no_library_candidate_leaves_reference_unresolved() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/api.js", "");
    assert!(resolve_svelte_lib_alias(&import("$lib/api"), &ctx).is_none());
}
