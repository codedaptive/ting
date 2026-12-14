use ::shared_model::{EdgeKind, Language, NodeKind};
use graph_reader::contracts::rows::node;
use tool_explore_gather::is_c_member_type_edge;

#[test]
fn only_c_family_type_references_are_member_edges() {
    let source = |kind, language| node("source", kind, "source", "source", "source", language, 1);
    for language in [Language::C, Language::Cpp, Language::Objc] {
        let source = source(NodeKind::Class, language);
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
        let source = source(kind, Language::C);
        assert!(is_c_member_type_edge(&source, EdgeKind::References), "{kind:?}");
    }

    for kind in [NodeKind::Function, NodeKind::Method] {
        let source = source(kind, Language::Cpp);
        assert!(!is_c_member_type_edge(&source, EdgeKind::References), "{kind:?}");
    }

    for language in [Language::Typescript, Language::Swift, Language::Java] {
        let source = source(NodeKind::Class, language);
        assert!(!is_c_member_type_edge(&source, EdgeKind::References), "{language:?}");
    }

    let source = source(NodeKind::Class, Language::Objc);
    for kind in [EdgeKind::Calls, EdgeKind::Contains, EdgeKind::Extends] {
        assert!(!is_c_member_type_edge(&source, kind), "{kind:?}");
    }
}
