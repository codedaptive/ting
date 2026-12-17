use shared_model::{fixtures::node, Language, NodeKind};

#[test]
fn node_preserves_identity_and_starts_without_modifiers() {
    for line in [0, 1, u32::MAX - 10] {
        let n = node("id", NodeKind::Class, "名", "q::名", "", Language::Rust, line);
        assert_eq!((n.id.as_str(), n.name.as_str(), n.qualified_name.as_str()), ("id", "名", "q::名"));
        assert_eq!((n.kind, n.language, n.file_path.as_str()), (NodeKind::Class, Language::Rust, ""));
        assert_eq!((n.start_line, n.end_line), (line, line + 10));
        assert_eq!((n.start_column, n.end_column, n.updated_at), (0, 0, 0));
        assert!(n.signature.is_none() && n.docstring.is_none() && n.visibility.is_none());
        assert!(n.is_exported.is_none() && n.is_async.is_none() && n.is_static.is_none() && n.is_abstract.is_none());
        assert!(n.decorators.is_none() && n.type_parameters.is_none() && n.return_type.is_none());
    }
}
