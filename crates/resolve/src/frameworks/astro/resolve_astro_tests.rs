// codechi:test rit
use super::resolve_astro::resolve_astro;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{context_of, node, uref};
use ::shared::{EdgeKind, Language, NodeKind, ReferenceKind};

// Fork frameworks.test.ts:2099-2131; astro.ts:51-78.
#[test]
fn zut_globals_and_known_virtual_imports_resolve_to_source() {
    let ctx = MemoryContext::default();
    for (name, kind) in [
        ("Astro", EdgeKind::Calls), ("Astro.props", EdgeKind::References),
        ("astro:content", EdgeKind::Imports), ("astro:assets/utils", EdgeKind::Imports),
        ("astro:actions", EdgeKind::Imports), ("astro:env", EdgeKind::Imports),
        ("astro:i18n", EdgeKind::Imports), ("astro:middleware", EdgeKind::Imports),
        ("astro:transitions", EdgeKind::Imports), ("astro:components", EdgeKind::Imports),
        ("astro:schema", EdgeKind::Imports),
    ] {
        let r = uref("component:a", name, ReferenceKind::Edge(kind), "src/pages/index.astro", Language::Astro, 1);
        let found = resolve_astro(&r, &ctx).unwrap();
        assert_eq!(found.target_node_id, "component:a", "{name}");
        assert_eq!(found.confidence, 1.0, "{name}");
    }
}

// Fork frameworks.test.ts:2126-2131; astro.ts:59-88.
#[test]
fn zut_unrecognized_names_and_non_import_virtual_modules_are_not_claimed() {
    let ctx = MemoryContext::default();
    for (name, kind) in [("astrolabe", EdgeKind::Calls), ("Astrological", EdgeKind::Calls), ("astro:unknown", EdgeKind::Imports), ("astro:content", EdgeKind::Calls)] {
        let r = uref("component:a", name, ReferenceKind::Edge(kind), "src/pages/index.astro", Language::Astro, 1);
        assert!(resolve_astro(&r, &ctx).is_none(), "{name}");
    }
}

// Fork astro.ts:80-98; astro-component-markup-only.test.ts:49-54.
#[test]
fn zut_component_heuristic_requires_astro_pascal_case_and_call_or_reference() {
    let ctx = context_of(vec![node("page", NodeKind::Component, "Page", "Page", "src/components/Page.astro", Language::Astro, 1)]);
    for kind in [EdgeKind::Calls, EdgeKind::References] {
        let r = uref("caller", "Page", ReferenceKind::Edge(kind), "src/pages/home.astro", Language::Astro, 1);
        let found = resolve_astro(&r, &ctx).unwrap();
        assert_eq!(found.target_node_id, "page");
        assert_eq!(found.confidence, 0.8);
        let ts = uref("caller", "Page", ReferenceKind::Edge(kind), "tests/test-utils.ts", Language::Typescript, 1);
        assert!(resolve_astro(&ts, &ctx).is_none());
    }
    let import = uref("caller", "Page", ReferenceKind::Edge(EdgeKind::Imports), "src/pages/home.astro", Language::Astro, 1);
    assert!(resolve_astro(&import, &ctx).is_none());
}

// Fork astro.ts:51-54; page-component.ts:37-44.
#[test]
fn zut_page_component_takes_precedence_over_name_heuristic() {
    let ctx = context_of(vec![node("own", NodeKind::Component, "Astro", "Astro", "src/pages/Astro.astro", Language::Astro, 1)]);
    let r = uref("route:src/pages/Astro.astro:/Astro:1", "Astro", ReferenceKind::Edge(EdgeKind::Calls), "src/pages/Astro.astro", Language::Astro, 1);
    let found = resolve_astro(&r, &ctx).unwrap();
    assert_eq!(found.target_node_id, "own");
    assert_eq!(found.confidence, 0.95);
}
