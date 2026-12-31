// codechi:test zut
use crate::tree_sitter::members_types::sibling_test_support::run;
use ::shared::Language;

#[test]
fn u1_sibling_extract_rtk_endpoints() {
    let result = run("javascript", Language::Javascript, "const api = createApi({ endpoints: b => ({ fetch: b.query({ query: () => target() }) }) });");
    let node = result.nodes.iter().find(|n| n.name == "fetch").expect("declared symbol");
    assert!(result.unresolved_references.iter().any(|r| r.from_node_id == node.id && r.reference_name == "target"));
}
