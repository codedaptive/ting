use fts_tokens::node_search_tokens;
use shared_model::{Language, Node, NodeKind};

#[test]
fn search_columns_are_separate() {
    let mut n = Node {
        id: "A".into(),
        name: "Name".into(),
        qualified_name: "A::Name".into(),
        kind: NodeKind::Class,
        file_path: "omitted".into(),
        language: Language::Rust,
        start_line: 1,
        end_line: 1,
        start_column: 0,
        end_column: 0,
        updated_at: 0,
        docstring: None,
        signature: None,
        visibility: None,
        is_exported: None,
        is_async: None,
        is_static: None,
        is_abstract: None,
        decorators: None,
        type_parameters: None,
        return_type: None,
    };
    assert_eq!(node_search_tokens(&n), ["a", "name", "a", "name"]);
    n.docstring = Some("A note".into());
    n.signature = Some("Name()".into());
    assert_eq!(node_search_tokens(&n), ["a", "name", "a", "name", "a", "note", "name"]);
}
