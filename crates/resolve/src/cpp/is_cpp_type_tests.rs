// codechi:test rit
//! `is_cpp_type`: C/C++ classes, structs, unions, enums and aliases only.

use super::is_cpp_type::is_cpp_type;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

#[test]
fn zut_each_type_kind_in_c_or_cpp_counts() {
    for kind in [NodeKind::Class, NodeKind::Struct, NodeKind::Union, NodeKind::Enum, NodeKind::TypeAlias] {
        for language in [Language::C, Language::Cpp] {
            assert!(is_cpp_type(&node("t", kind, "T", "T", "a.h", language, 1)), "{kind:?} {language:?}");
        }
    }
}

#[test]
fn zut_other_kinds_or_languages_do_not_count() {
    for kind in [NodeKind::Function, NodeKind::Method, NodeKind::Namespace, NodeKind::Variable] {
        assert!(!is_cpp_type(&node("t", kind, "T", "T", "a.h", Language::Cpp, 1)), "{kind:?}");
    }
    assert!(!is_cpp_type(&node("t", NodeKind::Struct, "T", "T", "a.h", Language::Objc, 1)));
}
