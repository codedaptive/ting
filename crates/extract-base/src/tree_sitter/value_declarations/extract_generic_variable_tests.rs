// codechi:test zut
use crate::tree_sitter::members_types::sibling_test_support::run;
use ::shared::Language;

#[test]
fn u1_sibling_extract_generic_variable() {
    let result = run("rust", Language::Rust, "const X: i32 = 1;");
    let node = result.nodes.iter().find(|n| n.name == "X").expect("declared symbol");
    assert!(!node.id.is_empty());
}
