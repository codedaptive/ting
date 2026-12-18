// codechi:test rit
use super::swift_memo::SwiftMemo;
use super::swift_types::SwiftTypes;
use crate::test_support::node_at;
use crate::test_support::swift_project;

const A: &str = "A.swift";

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_nested_types_full_path_and_a_top_level_types_name() {
    let ctx = swift_project(&[(
        A,
        "extension API.PackageController {\n    struct GetRoute {\n    }\n}\nstruct Top {}\n",
    )]);
    let memo = SwiftMemo::default();
    let t = SwiftTypes::new(&ctx, &memo);
    assert_eq!(
        t.type_path(&node_at(&ctx, A, 2)),
        "API::PackageController::GetRoute"
    );
    assert_eq!(t.type_path(&node_at(&ctx, A, 5)), "Top");
}
