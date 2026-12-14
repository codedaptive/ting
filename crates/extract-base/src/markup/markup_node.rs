//! `markup_node`: a node the hand-written markup extractors make themselves, with only the fields the fork sets.

use ::shared_model::Language;
use ::shared_model::Node;
use ::shared_model::NodeKind;

/// A node with `id`, `kind`, `name` and `qualified_name` in `file_path`, read as `language`, stamped `updated_at`;
/// on line 1, columns 0, and every optional field unset. Each caller sets the span and `is_exported` the fork's
/// object literal gives it.
pub fn markup_node(
    id: String,
    kind: NodeKind,
    name: &str,
    qualified_name: String,
    file_path: &str,
    language: Language,
    updated_at: i64,
) -> Node {
    Node {
        id,
        kind,
        name: name.to_string(),
        qualified_name,
        file_path: file_path.to_string(),
        language,
        start_line: 1,
        end_line: 1,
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
        updated_at,
    }
}
