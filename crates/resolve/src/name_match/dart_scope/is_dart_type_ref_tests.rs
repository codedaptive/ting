// codechi:test rit
//! Fork `name-matcher.ts:14553`: `dartTypeRef`.

use super::is_dart_type_ref::is_dart_type_ref;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;

fn type_ref(name: &str, kind: EdgeKind, language: Language) -> bool {
    is_dart_type_ref(&uref("caller", name, kind.into(), "lib/main.dart", language, 1))
}

#[test]
fn dart_references_and_inheritance_by_a_plain_name_are_type_refs() {
    assert!(type_ref("Report", EdgeKind::References, Language::Dart));
    assert!(type_ref("Report", EdgeKind::Extends, Language::Dart));
    assert!(type_ref("Report", EdgeKind::Implements, Language::Dart));
}

#[test]
fn dart_a_call_a_dotted_name_or_another_language_is_none() {
    assert!(!type_ref("Report", EdgeKind::Calls, Language::Dart));
    assert!(!type_ref("p.Report", EdgeKind::References, Language::Dart));
    assert!(!type_ref("Report", EdgeKind::References, Language::Kotlin));
}
