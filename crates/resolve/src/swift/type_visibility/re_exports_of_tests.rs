// codechi:test rit
use super::swift_memo::SwiftMemo;
use super::swift_types::SwiftTypes;
use crate::test_support::swift_project;

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_modules_exported_imports_by_identity_and_by_name() {
    let ctx = swift_project(&[
        (
            "Sources/Core/Exports.swift",
            "@_exported import Kit\nimport Hidden\n",
        ),
        ("App/Loose.swift", "@_exported import Other\n"),
    ]);
    let memo = SwiftMemo::default();
    let t = SwiftTypes::new(&ctx, &memo);
    let found = t.re_exports();
    let core = found
        .by_identity
        .get("Sources/Core")
        .cloned()
        .unwrap_or_default();
    assert_eq!(core.into_iter().collect::<Vec<_>>(), ["Kit"]);
    assert_eq!(found.by_identity.len(), 1);
    let named = found.by_name.get("Core").cloned().unwrap_or_default();
    assert_eq!(named.into_iter().collect::<Vec<_>>(), ["Sources/Core"]);
}
