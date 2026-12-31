// codechi:test zut
use crate::tree_sitter::members_types::sibling_test_support::run;
use ::shared::Language;

#[test]
fn u1_sibling_extract_ts_tuple_contract_names() {
    let result = run("typescript", Language::Typescript, "type Alias = [Service<\"fetch\", Custom>];");
    let node = result.nodes.iter().find(|n| n.name == "fetch").expect("declared symbol");
    assert!(!node.id.is_empty());
}
