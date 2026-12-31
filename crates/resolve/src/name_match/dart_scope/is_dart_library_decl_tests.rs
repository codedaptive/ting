// codechi:test rit
//! Fork `name-matcher.ts:5190-5194`: `isDartLibraryDecl`.

use super::is_dart_library_decl::is_dart_library_decl;
use ::resolve_base::test_support::node;
use ::shared::Language;
use ::shared::NodeKind;

#[test]
fn dart_top_level_function_and_class_are_library_declarations() {
    assert!(is_dart_library_decl(&node("f", NodeKind::Function, "run", "run", "a.dart", Language::Dart, 1)));
    assert!(is_dart_library_decl(&node("c", NodeKind::Class, "Report", "Report", "a.dart", Language::Dart, 1)));
}

#[test]
fn dart_an_owned_member_or_a_method_is_none() {
    assert!(!is_dart_library_decl(&node("m", NodeKind::Function, "run", "Report::run", "a.dart", Language::Dart, 1)));
    assert!(!is_dart_library_decl(&node("m", NodeKind::Method, "run", "run", "a.dart", Language::Dart, 1)));
}

#[test]
fn dart_another_languages_function_is_none() {
    assert!(!is_dart_library_decl(&node("k", NodeKind::Function, "run", "run", "a.kt", Language::Kotlin, 1)));
}
