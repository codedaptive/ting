// codechi:test zut
use crate::tree_sitter::members_types::sibling_test_support::run;
use ::shared::Language;

#[test]
fn u1_sibling_extract_dart_type_refs() {
    let result = run("dart", Language::Dart, "Custom f(Custom x) => x;");
    let node = result.nodes.iter().find(|n| n.name == "f").expect("declared symbol");
    assert!(result.unresolved_references.iter().any(|r| r.from_node_id == node.id && r.reference_name == "Custom"));
}
