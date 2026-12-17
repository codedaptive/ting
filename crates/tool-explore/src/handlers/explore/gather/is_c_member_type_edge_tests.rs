// codechi:test rit
use super::is_c_member_type_edge::is_c_member_type_edge;
use ::shared::{EdgeKind, Language, NodeKind};
use ::tool_support::project::test_project::node;

#[test]
fn zut_c_family_type_references_are_member_edges() {
    for language in [Language::C, Language::Cpp, Language::Objc] {
        let source = node("source", NodeKind::Class, "source", language);
        assert!(is_c_member_type_edge(&source, EdgeKind::References), "{language:?}");
    }
}

#[test]
fn zut_each_type_kind_reference_is_a_member_edge() {
    for kind in [
        NodeKind::Class,
        NodeKind::Struct,
        NodeKind::Union,
        NodeKind::Interface,
        NodeKind::Trait,
        NodeKind::Protocol,
        NodeKind::Enum,
        NodeKind::TypeAlias,
    ] {
        let source = node("source", kind, "source", Language::C);
        assert!(is_c_member_type_edge(&source, EdgeKind::References), "{kind:?}");
    }
}

#[test]
fn zut_c_family_function_and_method_references_are_not_member_edges() {
    for kind in [NodeKind::Function, NodeKind::Method] {
        let source = node("source", kind, "source", Language::Cpp);
        assert!(!is_c_member_type_edge(&source, EdgeKind::References), "{kind:?}");
    }
}

#[test]
fn zut_non_c_family_class_references_are_not_member_edges() {
    for language in [Language::Typescript, Language::Swift, Language::Java] {
        let source = node("source", NodeKind::Class, "source", language);
        assert!(!is_c_member_type_edge(&source, EdgeKind::References), "{language:?}");
    }
}

#[test]
fn zut_other_edge_kinds_from_a_c_family_class_are_not_member_edges() {
    let source = node("source", NodeKind::Class, "source", Language::Objc);
    for kind in [EdgeKind::Calls, EdgeKind::Contains, EdgeKind::Extends] {
        assert!(!is_c_member_type_edge(&source, kind), "{kind:?}");
    }
}
