// codechi:test rit
use super::swift_memo::SwiftMemo;
use super::swift_types::SwiftTypes;
use crate::test_support::node_at;
use crate::test_support::swift_project;

const A: &str = "A.swift";
const SRC: &str = "extension API.PackageController {
    struct GetRoute {
        func query() {}
    }
}
func top() {}
";

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn the_owner_with_the_outer_extension_read_as_written() {
    let ctx = swift_project(&[(A, SRC)]);
    let memo = SwiftMemo::default();
    let t = SwiftTypes::new(&ctx, &memo);
    assert_eq!(
        t.owner_path(&node_at(&ctx, A, 3)).as_deref(),
        Some("API::PackageController::GetRoute")
    );
    assert_eq!(t.owner_path(&node_at(&ctx, A, 6)), None);
}
