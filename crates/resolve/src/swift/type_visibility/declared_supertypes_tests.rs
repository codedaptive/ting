// codechi:test rit
use super::swift_memo::SwiftMemo;
use super::swift_types::SwiftTypes;
use crate::test_support::node_at;
use crate::test_support::swift_project;

const A: &str = "A.swift";

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn the_clause_names_without_qualifiers_or_generic_arguments() {
    let ctx = swift_project(&[(
        A,
        "struct HomeView: View, Kit.Sendable, Box<Int> where Int: P {\n}\nstruct Plain {\n}\n",
    )]);
    let memo = SwiftMemo::default();
    let t = SwiftTypes::new(&ctx, &memo);
    assert_eq!(
        t.declared_supertypes(&node_at(&ctx, A, 1)),
        ["View", "Sendable", "Box"]
    );
    assert!(t.declared_supertypes(&node_at(&ctx, A, 3)).is_empty());
}
