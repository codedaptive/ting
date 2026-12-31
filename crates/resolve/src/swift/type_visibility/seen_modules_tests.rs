// codechi:test rit
use super::swift_memo::SwiftMemo;
use super::swift_types::SwiftTypes;
use crate::test_support::swift_project;

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn imports_plus_what_seen_modules_and_the_own_module_re_export() {
    let ctx = swift_project(&[
        ("Sources/Core/Exports.swift", "@_exported import Kit\n"),
        ("Sources/Core/B.swift", "struct B {}\n"),
        ("Sources/App/A.swift", "import Core\n"),
        ("Sources/Tool/T.swift", "import Other\n"),
    ]);
    let memo = SwiftMemo::default();
    let t = SwiftTypes::new(&ctx, &memo);
    let seen = |f: &str| t.seen_modules(f).iter().cloned().collect::<Vec<_>>();
    assert_eq!(seen("Sources/App/A.swift"), ["Core", "Kit"]);
    assert_eq!(seen("Sources/Core/B.swift"), ["Kit"]);
    assert_eq!(seen("Sources/Tool/T.swift"), ["Other"]);
}
