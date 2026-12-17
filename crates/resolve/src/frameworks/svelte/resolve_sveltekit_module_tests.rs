// codechi:test rit
use super::resolve_sveltekit_module::resolve_sveltekit_module;
use ::resolve_base::test_support::uref;
use ::resolve_base::types::ResolvedBy;
use ::shared::{EdgeKind, Language, ReferenceKind};

// Fork src/resolution/frameworks/svelte.ts:34-44,127-135.
#[test]
fn known_virtual_modules_resolve_to_the_importing_file() {
    for name in [
        "$app/navigation", "$app/stores", "$app/environment", "$app/forms", "$app/paths",
        "$env/static/private", "$env/static/public", "$env/dynamic/private", "$env/dynamic/public",
    ] {
        let reference = uref("file:src/routes/+page.svelte", name, ReferenceKind::Edge(EdgeKind::Imports), "src/routes/+page.svelte", Language::Svelte, 1);
        let result = resolve_sveltekit_module(&reference).unwrap();
        assert_eq!(result.original, reference, "{name}");
        assert_eq!(result.target_node_id, "file:src/routes/+page.svelte", "{name}");
        assert_eq!(result.confidence, 1.0, "{name}");
        assert_eq!(result.resolved_by, ResolvedBy::Framework, "{name}");
    }
}

// Fork src/resolution/frameworks/svelte.ts:49-51,127-135.
#[test]
fn typescript_and_javascript_imports_resolve() {
    for language in [Language::Typescript, Language::Javascript] {
        let reference = uref("file:src/routes/+page.svelte", "$app/stores", ReferenceKind::Edge(EdgeKind::Imports), "src/routes/+page.svelte", language, 1);
        let result = resolve_sveltekit_module(&reference).unwrap();
        assert_eq!(result.original, reference);
        assert_eq!(result.target_node_id, "file:src/routes/+page.svelte");
        assert_eq!(result.confidence, 1.0);
        assert_eq!(result.resolved_by, ResolvedBy::Framework);
    }
}

// Fork src/resolution/frameworks/svelte.ts:34-44,127-135.
#[test]
fn virtual_module_prefix_matching_is_plain_starts_with() {
    for name in ["$app/formsextra", "$env/static/public/x"] {
        let reference = uref("file:src/routes/+page.svelte", name, ReferenceKind::Edge(EdgeKind::Imports), "src/routes/+page.svelte", Language::Svelte, 1);
        let result = resolve_sveltekit_module(&reference).unwrap();
        assert_eq!(result.original, reference, "{name}");
        assert_eq!(result.target_node_id, "file:src/routes/+page.svelte", "{name}");
        assert_eq!(result.confidence, 1.0, "{name}");
        assert_eq!(result.resolved_by, ResolvedBy::Framework, "{name}");
    }
}

// Fork src/resolution/frameworks/svelte.ts:34-44,127-135.
#[test]
fn other_imports_are_not_virtual_modules() {
    for name in ["$app/state", "$service-worker", "$lib/api", "$app", "./x"] {
        let reference = uref("file:src/routes/+page.svelte", name, ReferenceKind::Edge(EdgeKind::Imports), "src/routes/+page.svelte", Language::Svelte, 1);
        assert!(resolve_sveltekit_module(&reference).is_none(), "{name}");
    }
}

// Fork src/resolution/frameworks/svelte.ts:127-135.
#[test]
fn calls_do_not_resolve_as_virtual_module_imports() {
    let reference = uref("file:src/routes/+page.svelte", "$app/forms", ReferenceKind::Edge(EdgeKind::Calls), "src/routes/+page.svelte", Language::Svelte, 1);
    assert!(resolve_sveltekit_module(&reference).is_none());
}
