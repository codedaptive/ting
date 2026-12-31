// codechi:test zut
use super::test_support::run;
use ::shared::{Language, NodeKind};

// the default extractor stamps every node ArkTS, and a `struct` is a struct node.
#[test]
fn zut_the_default_extractor_stamps_arkts_and_extracts_structs() {
    let result = run("struct S {}\n");
    let nodes: Vec<_> = result.nodes.iter().map(|n| (n.kind, n.name.as_str(), n.language)).collect();
    assert_eq!(nodes, [(NodeKind::File, "Index.ets", Language::Arkts), (NodeKind::Struct, "S", Language::Arkts)]);
}
