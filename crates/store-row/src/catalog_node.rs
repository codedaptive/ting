//! `CatalogNode`: one node as the node catalog reads it.

use super::column_source::ColumnSource;
use super::read::{integer, parsed, text};
use super::row_error::RowError;
use graph_data::CatalogNode;

/// The `CatalogNode` a `nodes` row read with `row_id`, `id`, `name`, `qualified_name`, `kind`, `language` and
/// `file_path` holds. Unknown kind or language text is `RowError::UnknownValue`, as in `node_from_row`.
pub fn catalog_node_from_row<R: ColumnSource + ?Sized>(row: &R) -> Result<CatalogNode, RowError> {
    Ok(CatalogNode {
        row_id: integer(row, "row_id")?,
        id: text(row, "id")?,
        name: text(row, "name")?,
        qualified_name: text(row, "qualified_name")?,
        kind: parsed(row, "kind")?,
        language: parsed(row, "language")?,
        file_path: text(row, "file_path")?,
    })
}
