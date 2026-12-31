// codechi:test zut
use crate::tree_sitter::members_types::sibling_test_support::run;
use ::shared::Language;

#[test]
fn u1_sibling_extract_go_struct_field_refs() {
    let result = run("go", Language::Go, "package x; type Container struct { X Custom }");
    let node = result.nodes.iter().find(|n| n.name == "Container").expect("declared symbol");
    assert!(result.unresolved_references.iter().any(|r| r.from_node_id == node.id && r.reference_name == "Custom"));
}
