// codechi:test rit
use super::swift_memo::SwiftMemo;
use super::swift_types::SwiftTypes;
use crate::test_support::swift_project;

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_declaration_or_an_extension_names_a_type_a_function_does_not() {
    let ctx = swift_project(&[(
        "A.swift",
        "struct Box {}\nextension View {}\nfunc make() {}\n",
    )]);
    let memo = SwiftMemo::default();
    let t = SwiftTypes::new(&ctx, &memo);
    assert!(t.names_a_type("Box"));
    assert!(t.names_a_type("View"));
    assert!(!t.names_a_type("make"));
    assert!(!t.names_a_type("Kit"));
}
