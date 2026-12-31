// codechi:test rit
use super::DartValue;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

// Fork name-matcher.ts:5710-5712: an explicitly imported owner restricts the type declaration by file.
#[test]
fn zut_owner_predicate_selects_declaring_file() {
    let value = DartValue { type_name: "Box".into(), is_static: true, via_super: false, owner: Some("lib/a.dart".into()) };
    let owner = super::dart_owner_of(&value).unwrap();
    assert!(owner(&node("a", NodeKind::Class, "Box", "Box", "lib/a.dart", Language::Dart, 1)));
    assert!(!owner(&node("b", NodeKind::Class, "Box", "Box", "lib/b.dart", Language::Dart, 1)));
}
