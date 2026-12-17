use crate::{Language, Node, NodeKind};

/// A node with default flags; `start_line` is the only position a test sets.
pub fn node(
    id: &str,
    kind: NodeKind,
    name: &str,
    qualified_name: &str,
    file_path: &str,
    language: Language,
    start_line: u32,
) -> Node {
    Node {
        id: id.into(),
        kind,
        name: name.into(),
        qualified_name: qualified_name.into(),
        file_path: file_path.into(),
        language,
        start_line,
        end_line: start_line + 10,
        start_column: 0,
        end_column: 0,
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
        updated_at: 0,
    }
}
