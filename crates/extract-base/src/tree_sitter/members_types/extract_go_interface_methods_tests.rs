// codechi:test zut
use crate::tree_sitter::members_types::sibling_test_support::run;
use ::shared::Language;

#[test]
fn u1_sibling_extract_go_interface_methods() {
    let result = run("go", Language::Go, "package x; type Contract interface { Read() Custom }");
    let node = result.nodes.iter().find(|n| n.name == "Read").expect("declared symbol");
    assert!(result.unresolved_references.iter().any(|r| r.from_node_id == node.id && r.reference_name == "Custom"));
}
