// codechi:test rit
use super::is_exported_import::is_exported_import;
use ::resolve_base::test_support::node;
use ::shared::Language;
use ::shared::NodeKind;

fn import(signature: Option<&str>) -> bool {
    let mut n = node(
        "i",
        NodeKind::Import,
        "Kit",
        "Kit",
        "A.swift",
        Language::Swift,
        1,
    );
    n.signature = signature.map(str::to_string);
    is_exported_import(&n)
}

#[test]
fn the_attribute_must_come_before_the_import_keyword() {
    assert!(import(Some("@_exported import Kit")));
    assert!(import(Some("@_exported public import Kit")));
    assert!(!import(Some("import Kit")));
    assert!(!import(Some("@testable import Kit")));
    assert!(!import(None));
}
