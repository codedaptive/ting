// codechi:test rit
use super::swift_memo::SwiftMemo;
use super::swift_types::SwiftTypes;
use crate::test_support::swift_project;

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn one_qualifier_that_names_no_project_type() {
    let ctx = swift_project(&[("A.swift", "enum Box {}\n")]);
    let memo = SwiftMemo::default();
    let t = SwiftTypes::new(&ctx, &memo);
    assert!(t.module_qualified("HTTPStatus", "Vapor::HTTPStatus"));
    assert!(!t.module_qualified("HTTPStatus", "Box::HTTPStatus"));
    assert!(!t.module_qualified("HTTPStatus", "A::Vapor::HTTPStatus"));
    assert!(!t.module_qualified("HTTPStatus", "HTTPStatus"));
}
