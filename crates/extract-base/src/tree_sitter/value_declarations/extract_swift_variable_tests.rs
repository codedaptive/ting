// codechi:test zut
use crate::tree_sitter::members_types::sibling_test_support::run;
use ::shared::Language;

#[test]
fn u1_sibling_extract_swift_variable() {
    let result = run("swift", Language::Swift, "let x = 1");
    let node = result.nodes.iter().find(|n| n.name == "x").expect("declared symbol");
    assert!(!node.id.is_empty());
}
