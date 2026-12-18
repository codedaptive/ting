// codechi:test rit
use super::swift_memo::SwiftMemo;
use super::swift_unresolved_type_member_edges::swift_unresolved_type_member_edges;
use crate::test_support::node_at;
use crate::test_support::swift_project;
use ::resolve_base::test_support::uref;
use ::resolve_base::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::Language;

const A: &str = "A.swift";
const SRC: &str = "struct MyTool: ParsableCommand {
    func run() {}
}
typealias Alias = Int
";

fn call(name: &str) -> UnresolvedRef {
    uref(
        "f",
        name,
        EdgeKind::Calls.into(),
        "B.swift",
        Language::Swift,
        1,
    )
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn an_external_member_of_a_project_type_gives_one_references_edge() {
    let ctx = swift_project(&[(A, SRC)]);
    let memo = SwiftMemo::default();
    let refs = [call("MyTool.main"), call("MyTool.main")];
    let edges = swift_unresolved_type_member_edges(&refs, &ctx, &memo);
    assert_eq!(edges.len(), 1);
    assert_eq!(edges[0].kind, EdgeKind::References);
    assert_eq!(edges[0].target, node_at(&ctx, A, 1).id);
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_declared_member_an_alias_or_an_unknown_type_gives_none() {
    let ctx = swift_project(&[(A, SRC)]);
    let memo = SwiftMemo::default();
    let refs = [
        call("MyTool.run"),
        call("Alias.max"),
        call("JSONDecoder.decode"),
    ];
    assert!(swift_unresolved_type_member_edges(&refs, &ctx, &memo).is_empty());
}
