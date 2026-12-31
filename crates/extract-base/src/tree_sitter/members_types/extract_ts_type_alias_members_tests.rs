// codechi:test zut
use crate::tree_sitter::members_types::sibling_test_support::run;
use ::shared::Language;

#[test]
fn u1_sibling_extract_ts_type_alias_members() {
    let result = run("typescript", Language::Typescript, "type Alias = { item: Custom };");
    let node = result.nodes.iter().find(|n| n.name == "item").expect("declared symbol");
    assert_eq!(node.signature.as_deref(), Some("item: Custom"));
}
