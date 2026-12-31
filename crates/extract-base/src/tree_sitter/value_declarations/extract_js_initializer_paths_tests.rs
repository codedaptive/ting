// codechi:test zut
use crate::tree_sitter::members_types::sibling_test_support::run;
use ::shared::Language;

#[test]
fn u1_sibling_extract_js_initializer_paths() {
    let result = run("javascript", Language::Javascript, "const x = build();");
    let node = result.nodes.iter().find(|n| n.name == "x").expect("declared symbol");
    assert!(result.unresolved_references.iter().any(|r| r.from_node_id == node.id && r.reference_name == "build"));
}
