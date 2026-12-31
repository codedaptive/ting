// codechi:test rit
//! Fork `name-matcher.ts:14551`: the name test of `dartBare`.

use super::is_plain_dart_call::is_plain_dart_call;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;

fn plain_call(name: &str, kind: EdgeKind, language: Language) -> bool {
    is_plain_dart_call(&uref("caller", name, kind.into(), "lib/main.dart", language, 1))
}

#[test]
fn dart_a_call_by_a_plain_name_is_one() {
    assert!(plain_call("family", EdgeKind::Calls, Language::Dart));
    assert!(plain_call("$x", EdgeKind::Calls, Language::Dart));
}

#[test]
fn dart_a_reference_a_dotted_name_or_another_language_is_none() {
    assert!(!plain_call("family", EdgeKind::References, Language::Dart));
    assert!(!plain_call("a.family", EdgeKind::Calls, Language::Dart));
    assert!(!plain_call("family", EdgeKind::Calls, Language::Kotlin));
}
