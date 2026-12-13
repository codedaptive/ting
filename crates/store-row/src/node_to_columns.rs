//! `node_to_columns`: a `Node` as the values of a `nodes` row.

use super::row_error::RowError;
use super::sql_value::SqlValue;
use super::write::{flag, integer, json, optional_text, text};
use ::shared_model::Node;

/// The `nodes` columns for `node`, as the fork writes them in `INSERT OR REPLACE INTO nodes (...)`. An unset flag
/// is written as 0, as the fork writes it, so it reads back as `Some(false)`.
/// An error only when a JSON column cannot be encoded (`RowError::Unencodable`).
pub fn node_to_columns(node: &Node) -> Result<Vec<(&'static str, SqlValue)>, RowError> {
    Ok(vec![
        ("id", text(&node.id)),
        ("kind", text(node.kind.as_str())),
        ("name", text(&node.name)),
        ("qualified_name", text(&node.qualified_name)),
        ("file_path", text(&node.file_path)),
        ("language", text(node.language.as_str())),
        ("start_line", integer(node.start_line)),
        ("end_line", integer(node.end_line)),
        ("start_column", integer(node.start_column)),
        ("end_column", integer(node.end_column)),
        ("docstring", optional_text(node.docstring.as_deref())),
        ("signature", optional_text(node.signature.as_deref())),
        ("visibility", optional_text(node.visibility.map(|v| v.as_str()))),
        ("is_exported", flag(node.is_exported)),
        ("is_async", flag(node.is_async)),
        ("is_static", flag(node.is_static)),
        ("is_abstract", flag(node.is_abstract)),
        ("decorators", json("decorators", node.decorators.as_ref())?),
        ("type_parameters", json("type_parameters", node.type_parameters.as_ref())?),
        ("return_type", optional_text(node.return_type.as_deref())),
        ("updated_at", integer(node.updated_at)),
    ])
}
