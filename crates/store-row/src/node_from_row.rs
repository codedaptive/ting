//! `node_from_row`: a `nodes` row as a `Node` (the fork's `rowToNode`).

use super::column_source::ColumnSource;
use super::read::{flag, integer, json, optional_parsed, optional_text, parsed, text};
use super::row_error::RowError;
use ::shared_model::Node;

/// The `Node` a `nodes` row holds. As in the fork, every flag reads as `Some(true)` or `Some(false)`, never `None`.
/// `decorators` and `type_parameters` read as `None` when NULL, empty or not a JSON list of strings.
pub fn node_from_row<R: ColumnSource + ?Sized>(row: &R) -> Result<Node, RowError> {
    Ok(Node {
        id: text(row, "id")?,
        kind: parsed(row, "kind")?,
        name: text(row, "name")?,
        qualified_name: text(row, "qualified_name")?,
        file_path: text(row, "file_path")?,
        language: parsed(row, "language")?,
        start_line: integer(row, "start_line")?,
        end_line: integer(row, "end_line")?,
        start_column: integer(row, "start_column")?,
        end_column: integer(row, "end_column")?,
        docstring: optional_text(row, "docstring")?,
        signature: optional_text(row, "signature")?,
        visibility: optional_parsed(row, "visibility")?,
        is_exported: Some(flag(row, "is_exported")),
        is_async: Some(flag(row, "is_async")),
        is_static: Some(flag(row, "is_static")),
        is_abstract: Some(flag(row, "is_abstract")),
        decorators: json(row, "decorators"),
        type_parameters: json(row, "type_parameters"),
        return_type: optional_text(row, "return_type")?,
        updated_at: integer(row, "updated_at")?,
    })
}
