// codechi:test zut
use crate::tree_sitter::members_types::sibling_test_support::run;
use ::shared::Language;

#[test]
fn u1_sibling_extract_c_variables() {
    let result = run("c", Language::C, "int x = 1;");
    let node = result.nodes.iter().find(|n| n.name == "x").expect("declared symbol");
    assert_eq!(node.signature.as_deref(), Some("= 1"));
}
