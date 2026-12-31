// codechi:test zut
use crate::tree_sitter::members_types::sibling_test_support::run;
use ::shared::Language;

#[test]
fn u1_sibling_extract_go_variables() {
    let result = run("go", Language::Go, "package x; var X = build()");
    let node = result.nodes.iter().find(|n| n.name == "X").expect("declared symbol");
    assert_eq!(node.signature.as_deref(), Some("= build()"));
}
