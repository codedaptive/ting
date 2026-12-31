// codechi:test zut
use crate::tree_sitter::members_types::sibling_test_support::run;
use ::shared::Language;

#[test]
fn u1_sibling_rust_item_owner() {
    let result = run("rust", Language::Rust, "impl Limits { const X: i32 = 1; }");
    let node = result.nodes.iter().find(|n| n.name == "X").expect("declared symbol");
    assert_eq!(node.qualified_name, "Limits::X");
}
