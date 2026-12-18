// codechi:test rit
use super::swift_memo::SwiftMemo;
use super::swift_types::SwiftTypes;
use crate::test_support::node_at;
use crate::test_support::swift_project;

const A: &str = "A.swift";
const SRC: &str = "extension View2 {
    func y() {}
}
struct View3 {}
extension View3 {
}
";

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_name_only_extended_gives_its_extensions_by_path() {
    let ctx = swift_project(&[(A, SRC)]);
    let memo = SwiftMemo::default();
    let t = SwiftTypes::new(&ctx, &memo);
    let only = t.extensions_only("View2");
    assert_eq!(only.len(), 1);
    assert_eq!(only[0].0, "View2");
    assert_eq!(only[0].1[0].id, node_at(&ctx, A, 1).id);
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_declared_or_unknown_name_gives_nothing() {
    let ctx = swift_project(&[(A, SRC)]);
    let memo = SwiftMemo::default();
    let t = SwiftTypes::new(&ctx, &memo);
    assert!(t.extensions_only("View3").is_empty());
    assert!(t.extensions_only("Nope").is_empty());
}
