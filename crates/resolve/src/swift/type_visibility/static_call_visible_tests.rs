// codechi:test rit
use super::swift_memo::SwiftMemo;
use super::swift_types::SwiftTypes;
use crate::test_support::node_at;
use crate::test_support::swift_project;

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn same_module_imported_or_ungated_is_visible() {
    let ctx = swift_project(&[
        ("Sources/Kit/T.swift", "struct T {}\n"),
        ("App/Loose.swift", "struct L {}\n"),
        ("Sources/App/A.swift", "import Kit\n"),
        ("Sources/App/B.swift", "import Foundation\n"),
    ]);
    let memo = SwiftMemo::default();
    let t = SwiftTypes::new(&ctx, &memo);
    let kit = node_at(&ctx, "Sources/Kit/T.swift", 1);
    assert!(t.static_call_visible(&kit, "Sources/Kit/U.swift"));
    assert!(t.static_call_visible(&kit, "Sources/App/A.swift"));
    assert!(!t.static_call_visible(&kit, "Sources/App/B.swift"));
    let loose = node_at(&ctx, "App/Loose.swift", 1);
    assert!(t.static_call_visible(&loose, "Sources/App/B.swift"));
}
