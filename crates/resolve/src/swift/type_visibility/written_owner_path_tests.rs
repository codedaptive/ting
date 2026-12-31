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
struct Plain {
    func run() {}
}
";

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn the_outer_extensions_written_path_replaces_its_last_segment() {
    let ctx = swift_project(&[(A, SRC)]);
    let memo = SwiftMemo::default();
    let t = SwiftTypes::new(&ctx, &memo);
    assert_eq!(
        t.written_owner_path("PackageController::GetRoute", &node_at(&ctx, A, 3)),
        "API::PackageController::GetRoute"
    );
    assert_eq!(t.written_owner_path("Plain", &node_at(&ctx, A, 7)), "Plain");
}
