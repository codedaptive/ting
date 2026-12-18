// codechi:test rit
use super::swift_memo::SwiftMemo;
use super::swift_types::SwiftTypes;
use crate::test_support::node_at;
use crate::test_support::swift_project;

const A: &str = "A.swift";
const B: &str = "B.swift";
const C: &str = "C.swift";

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn the_declaration_and_the_extensions_of_its_path_only() {
    let ctx = swift_project(&[
        (A, "struct T {}\nenum Other {\n    struct T {}\n}\n"),
        (B, "extension T {\n}\n"),
        (C, "extension Other.T {\n}\n"),
    ]);
    let memo = SwiftMemo::default();
    let t = SwiftTypes::new(&ctx, &memo);
    let ids = |v: Vec<::shared::Node>| v.into_iter().map(|n| n.id).collect::<Vec<_>>();
    let top = node_at(&ctx, A, 1);
    assert_eq!(
        ids(t.type_nodes_at(&top, "T")),
        [top.id.clone(), node_at(&ctx, B, 1).id]
    );
    let nested = node_at(&ctx, A, 3);
    assert_eq!(
        ids(t.type_nodes_at(&nested, "Other::T")),
        [nested.id.clone(), node_at(&ctx, C, 1).id]
    );
}
