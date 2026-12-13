//! `edge_from_row`: an `edges` row as an `Edge` (the fork's `rowToEdge`).

use super::column_source::ColumnSource;
use super::read::{coordinate, json, optional_parsed, parsed, text};
use super::row_error::RowError;
use ::shared_model::Edge;

/// The `Edge` an `edges` row holds; its `id` column is not read. A `line` or `col` holding `ABSENT_COORDINATE` (-1)
/// or NULL reads as `None`. `metadata` reads as `None` when it is NULL, empty, malformed JSON (the fork keeps such
/// rows as ordinary edges) or JSON that is not an object (`null`, `[]`).
pub fn edge_from_row<R: ColumnSource + ?Sized>(row: &R) -> Result<Edge, RowError> {
    Ok(Edge {
        source: text(row, "source")?,
        target: text(row, "target")?,
        kind: parsed(row, "kind")?,
        metadata: json(row, "metadata"),
        line: coordinate(row, "line")?,
        column: coordinate(row, "col")?,
        provenance: optional_parsed(row, "provenance")?,
    })
}
