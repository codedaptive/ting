// codechi:test rit
use super::swift_memo::SwiftMemo;
use super::swift_types::SwiftTypes;
use crate::test_support::swift_project;

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn each_import_by_its_name_before_the_first_dot() {
    let ctx = swift_project(&[(
        "A.swift",
        "import Kit\nimport struct Foundation.Date\n@testable import App\n",
    )]);
    let memo = SwiftMemo::default();
    let t = SwiftTypes::new(&ctx, &memo);
    let seen = t.imported_modules("A.swift");
    for name in ["Kit", "Foundation", "App"] {
        assert!(seen.contains(name), "{name}: {seen:?}");
    }
    assert!(!seen.contains("Date"));
    assert!(t.imported_modules("Missing.swift").is_empty());
}
