use ::shared::{EdgeKind, Language, NodeKind};
use ::tool_support_project::test_project::node;
use tool_explore_gather::is_c_member_type_edge;

#[test]
fn only_c_family_type_references_are_member_edges() {
    for language in [Language::C, Language::Cpp, Language::Objc] {
        let source = node("source", NodeKind::Class, "source", language);
        assert!(is_c_member_type_edge(&source, EdgeKind::References), "{language:?}");
    }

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

    for kind in [NodeKind::Function, NodeKind::Method] {
        let source = node("source", kind, "source", Language::Cpp);
        assert!(!is_c_member_type_edge(&source, EdgeKind::References), "{kind:?}");
    }

    for language in [Language::Typescript, Language::Swift, Language::Java] {
        let source = node("source", NodeKind::Class, "source", language);
        assert!(!is_c_member_type_edge(&source, EdgeKind::References), "{language:?}");
    }

    let source = node("source", NodeKind::Class, "source", Language::Objc);
    for kind in [EdgeKind::Calls, EdgeKind::Contains, EdgeKind::Extends] {
        assert!(!is_c_member_type_edge(&source, kind), "{kind:?}");
    }
}
