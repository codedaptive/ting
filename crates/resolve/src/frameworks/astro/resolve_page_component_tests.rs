// codechi:test rit
use super::resolve_page_component::resolve_page_component;
use ::resolve_base::test_support::{context_of, node, uref};
use ::shared::{EdgeKind, Language, NodeKind, ReferenceKind};

// Fork page-component.ts:37-44; file-routed-page-component.test.ts:98-104.
#[test]
fn zut_page_call_resolves_only_its_own_matching_component() {
    let ctx = context_of(vec![
        node("other", NodeKind::Component, "index", "index", "src/pages/index.astro", Language::Astro, 1),
        node("wrong-kind", NodeKind::Function, "index", "index", "src/pages/blog/index.astro", Language::Astro, 1),
        node("own", NodeKind::Component, "index", "index", "src/pages/blog/index.astro", Language::Astro, 1),
    ]);
    let r = uref("route:src/pages/blog/index.astro:/blog:1", "index", ReferenceKind::Edge(EdgeKind::Calls), "src/pages/blog/index.astro", Language::Astro, 1);
    let found = resolve_page_component(&r, &ctx).unwrap();
    assert_eq!(found.target_node_id, "own");
    assert_eq!(found.confidence, 0.95);
}

// Fork page-component.ts:38-44.
#[test]
fn zut_other_reference_kinds_and_route_sources_do_not_resolve() {
    let ctx = context_of(vec![node("own", NodeKind::Component, "index", "index", "src/pages/index.astro", Language::Astro, 1)]);
    for (from, kind, name) in [
        ("route:src/pages/index.astro:/:1", EdgeKind::References, "index"),
        ("route:src/pages/other.astro:/:1", EdgeKind::Calls, "index"),
        ("component:index", EdgeKind::Calls, "index"),
        ("route:src/pages/index.astro:/:1", EdgeKind::Calls, "other"),
    ] {
        let r = uref(from, name, ReferenceKind::Edge(kind), "src/pages/index.astro", Language::Astro, 1);
        assert!(resolve_page_component(&r, &ctx).is_none());
    }
}
