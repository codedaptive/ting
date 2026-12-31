// codechi:test rit
use super::page_component_ref::page_component_ref;
use ::resolve_base::test_support::node;
use ::shared::{EdgeKind, Language, NodeKind, ReferenceKind};

// Fork page-component.ts:17-35; file-routed-page-component.test.ts:98-104.
#[test]
fn zut_page_reference_uses_basename_and_route_identity() {
    let route = node("route:src/pages/blog/index.astro:/blog:1", NodeKind::Route, "/blog", "/blog", "src/pages/blog/index.astro", Language::Astro, 1);
    let r = page_component_ref(&route, ".astro", Language::Astro);
    assert_eq!(r.from_node_id, "route:src/pages/blog/index.astro:/blog:1");
    assert_eq!(r.reference_name, "index");
    assert_eq!(r.reference_kind, ReferenceKind::Edge(EdgeKind::Calls));
    assert_eq!((r.line, r.column), (1, 0));
    assert_eq!(r.file_path, "src/pages/blog/index.astro");
    assert_eq!(r.language, Language::Astro);
    assert_eq!(r.candidates, Some(vec!["index".to_owned()]));
}

// Fork page-component.ts:17-20.
#[test]
fn zut_basename_handles_windows_and_unmatched_extension() {
    let route = node("r", NodeKind::Route, "/", "/", r"src\pages\about.vue", Language::Astro, 1);
    assert_eq!(page_component_ref(&route, ".astro", Language::Astro).reference_name, "about.vue");
}
