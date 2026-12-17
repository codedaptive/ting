// codechi:test rit
use super::svelte_framework::SvelteFramework;
use crate::frameworks::FrameworkResolver;
use crate::rust::RustMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::resolve_base::types::ResolvedBy;
use ::shared::{EdgeKind, Language, NodeKind, ReferenceKind};

mod integration {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn zit_extract_stamps_its_node_with_the_clock_time() {
        let before = i64::try_from(SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis()).unwrap();
        let result = SvelteFramework.extract("src/routes/login/+page.svelte", "");
        let after = i64::try_from(SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis()).unwrap();
        assert_eq!(result.nodes.len(), 1);
        let timestamp = result.nodes[0].updated_at;
        assert!(before <= timestamp && timestamp <= after);
    }

    // Fork src/resolution/frameworks/svelte.ts:154-190.
    #[test]
    fn zit_a_non_route_file_extracts_nothing() {
        let extracted = SvelteFramework.extract("src/App.svelte", "<script>let count = 1;</script>");
        assert!(extracted.nodes.is_empty());
        assert!(extracted.references.is_empty());
        assert!(extracted.failures.is_empty());
    }

    // Fork src/resolution/frameworks/svelte.ts:154-190.
    #[test]
    fn zit_page_extracts_one_route_without_references_or_failures() {
        let extracted = SvelteFramework.extract("src/routes/login/+page.svelte", "");
        assert_eq!(extracted.nodes.len(), 1);
        assert_eq!(extracted.nodes[0].id, "route:src/routes/login/+page.svelte:/login:1");
        assert!(extracted.references.is_empty());
        assert!(extracted.failures.is_empty());
    }

    // Fork src/resolution/frameworks/svelte.ts:154-190,243-258.
    #[test]
    fn zit_layout_extracts_nothing() {
        let extracted = SvelteFramework.extract("src/routes/+layout.svelte", "");
        assert!(extracted.nodes.is_empty());
        assert!(extracted.references.is_empty());
        assert!(extracted.failures.is_empty());
    }
}

// Fork src/resolution/frameworks/svelte.ts:46-51.
#[test]
fn zut_framework_name_is_svelte() {
    assert_eq!(SvelteFramework.name(), "svelte");
}

// Fork src/resolution/frameworks/svelte.ts:48.
#[test]
fn zut_extraction_language_is_svelte() {
    assert_eq!(SvelteFramework.languages(), Some(&[Language::Svelte][..]));
}

// Fork src/resolution/frameworks/svelte.ts:49-51.
#[test]
fn zut_resolution_languages_include_svelte_typescript_and_javascript() {
    assert_eq!(SvelteFramework.resolve_languages(), Some(&[Language::Svelte, Language::Typescript, Language::Javascript][..]));
}

// Fork src/resolution/frameworks/svelte.ts:46-51; this port keeps the extension defaults.
#[test]
fn zut_lib_alias_is_not_claimed() {
    assert!(!SvelteFramework.claims_reference("$lib/api"));
}

// Fork src/resolution/frameworks/svelte.ts:46-51; this port keeps the extension defaults.
#[test]
fn zut_lib_alias_is_not_owned() {
    let ctx = MemoryContext::default();
    let reference = uref("caller", "$lib/api", ReferenceKind::Edge(EdgeKind::Imports), "src/routes/+page.server.js", Language::Javascript, 1);
    assert!(!SvelteFramework.owns_reference(&reference, &ctx));
}

// Fork src/resolution/frameworks/svelte.ts:127-135.
#[test]
fn zut_app_stores_import_resolves_to_the_source_file() {
    let reference = uref("file:src/routes/+page.svelte", "$app/stores", ReferenceKind::Edge(EdgeKind::Imports), "src/routes/+page.svelte", Language::Svelte, 1);
    let result = SvelteFramework.resolve(&reference, &MemoryContext::default(), &RustMemo::default());
    assert!(result.is_some(), "the $app/stores import should resolve");
    let result = result.unwrap();
    assert_eq!(result.target_node_id, "file:src/routes/+page.svelte");
    assert_eq!(result.confidence, 1.0);
    assert_eq!(result.resolved_by, ResolvedBy::Framework);
}

// Fork src/resolution/frameworks/svelte.ts:74-84; rune resolution is not ported.
#[test]
fn zut_rune_calls_are_not_resolved() {
    let reference = uref("file:src/routes/+page.svelte", "$derived.by", ReferenceKind::Edge(EdgeKind::Calls), "src/routes/+page.svelte", Language::Svelte, 1);
    assert!(SvelteFramework.resolve(&reference, &MemoryContext::default(), &RustMemo::default()).is_none());
}

// Fork src/resolution/frameworks/svelte.ts:53-61.
#[test]
fn zut_detect_delegates_to_svelte_detection() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("package.json", r#"{"dependencies":{"svelte":"5"}}"#);
    assert_eq!(SvelteFramework.detect(&ctx), Ok(true));
}

// Fork src/resolution/frameworks/svelte.ts:105-124.
#[test]
fn zut_resolve_delegates_to_lib_alias_resolution() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/lib/api.js", "");
    ctx.add_node(node("api-file", NodeKind::File, "api", "api", "src/lib/api.js", Language::Javascript, 1));
    let reference = uref("caller", "$lib/api", ReferenceKind::Edge(EdgeKind::Imports), "src/routes/+page.server.js", Language::Javascript, 1);
    let result = SvelteFramework.resolve(&reference, &ctx, &RustMemo::default()).unwrap();
    assert_eq!(result.target_node_id, "api-file");
    assert_eq!(result.confidence, 0.9);
    assert_eq!(result.resolved_by, ResolvedBy::Framework);
}
