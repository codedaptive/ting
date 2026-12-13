//! `unresolved_reference_from_row`: an `unresolved_refs` row as an `UnresolvedReference`.

use super::column_source::ColumnSource;
use super::read::{integer, json, optional_integer, optional_parsed, optional_text, parsed, text};
use super::row_error::RowError;
use ::shared_model::UnresolvedReference;

/// The `UnresolvedReference` an `unresolved_refs` row holds, as the fork's `SELECT *` readers build it.
/// - `row_id` is the row's `id`, or `None` when the query did not select it.
/// - `file_path` and `language` read as written, `''` and `unknown` included (the fork does not map them back to
///   undefined).
/// - `candidates` reads as `None` when NULL, empty or not a JSON list of strings.
/// - `status` and `name_tail` are not part of the type and are not read.
pub fn unresolved_reference_from_row<R: ColumnSource + ?Sized>(row: &R) -> Result<UnresolvedReference, RowError> {
    Ok(UnresolvedReference {
        from_node_id: text(row, "from_node_id")?,
        reference_name: text(row, "reference_name")?,
        reference_kind: parsed(row, "reference_kind")?,
        line: integer(row, "line")?,
        column: integer(row, "col")?,
        file_path: optional_text(row, "file_path")?,
        language: optional_parsed(row, "language")?,
        candidates: json(row, "candidates"),
        row_id: optional_integer(row, "id")?,
    })
}
