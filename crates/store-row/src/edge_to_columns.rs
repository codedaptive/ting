//! `edge_to_columns`: an `Edge` as the values of an `edges` row.

use super::row_error::RowError;
use super::sql_value::SqlValue;
use super::write::{coordinate, json, optional_text, text};
use ::shared_model::Edge;

/// The `edges` columns for `edge`. The row id is left to the database. The column is stored as `col`; an absent
/// line or column is stored as `ABSENT_COORDINATE` (-1), never NULL, so the table's unique constraint dedups
/// coordinate-less edges. `metadata` is JSON text with its keys in their order.
/// An error only when a JSON column cannot be encoded (`RowError::Unencodable`).
pub fn edge_to_columns(edge: &Edge) -> Result<Vec<(&'static str, SqlValue)>, RowError> {
    Ok(vec![
        ("source", text(&edge.source)),
        ("target", text(&edge.target)),
        ("kind", text(edge.kind.as_str())),
        ("metadata", json("metadata", edge.metadata.as_ref())?),
        ("line", coordinate(edge.line)),
        ("col", coordinate(edge.column)),
        ("provenance", optional_text(edge.provenance.map(|p| p.as_str()))),
    ])
}

/// The value `edges.line` and `edges.col` hold for an edge without that coordinate. The columns are NOT NULL, so
/// the table's unique constraint on `(source, target, kind, line, col)` folds coordinate-less edges together:
/// SQLite treats every NULL as distinct, and PersistenceKit cannot declare the fork's `IFNULL(line, -1)` expression
/// index. A coordinate is a `u32`, so -1 is never a real one.
pub const ABSENT_COORDINATE: i64 = -1;
