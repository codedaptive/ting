// codechi:test zut
use crate::tree_sitter::members_types::sibling_test_support::run;
use ::shared::Language;

#[test]
fn u1_sibling_walk_csharp_type_position() {
    let result = run("csharp", Language::Csharp, "class C { Custom[] x; }");
    let node = result.nodes.iter().find(|n| n.name == "x").expect("declared symbol");
    assert!(result.unresolved_references.iter().any(|r| r.from_node_id == node.id && r.reference_name == "Custom"));
}
