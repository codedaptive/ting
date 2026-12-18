// codechi:test rit
use super::swift_memo::SwiftMemo;
use super::swift_types::SwiftTypes;
use crate::test_support::swift_project;

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn as_written_or_behind_a_module_that_names_no_type() {
    let ctx = swift_project(&[("A.swift", "enum Box {}\n")]);
    let memo = SwiftMemo::default();
    let t = SwiftTypes::new(&ctx, &memo);
    assert!(t.is_path("Tool", "Tool"));
    assert!(t.is_path("Kit::Tool", "Tool"));
    assert!(!t.is_path("Box::Tool", "Tool"));
    assert!(!t.is_path("Tool", "Kit::Tool"));
}
