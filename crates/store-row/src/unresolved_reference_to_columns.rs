//! `unresolved_reference_to_columns`: an `UnresolvedReference` as the values of an `unresolved_refs` row.

use super::row_error::RowError;
use super::sql_value::SqlValue;
use super::write::{integer, json, text};
use ::shared_model::UnresolvedReference;

/// The `unresolved_refs` columns for `reference`, as the fork writes them in `INSERT INTO unresolved_refs (...)`.
/// A missing file path is written as `''` and a missing language as `'unknown'` (both columns are NOT NULL).
/// The row id, `status` (`'pending'`) and `name_tail` (`''`) are left to the column defaults. `row_id` is not
/// written.
/// An error only when a JSON column cannot be encoded (`RowError::Unencodable`).
pub fn unresolved_reference_to_columns(
    reference: &UnresolvedReference,
) -> Result<Vec<(&'static str, SqlValue)>, RowError> {
    Ok(vec![
        ("from_node_id", text(&reference.from_node_id)),
        ("reference_name", text(&reference.reference_name)),
        ("reference_kind", text(reference.reference_kind.as_str())),
        ("line", integer(reference.line)),
        ("col", integer(reference.column)),
        ("candidates", json("candidates", reference.candidates.as_ref())?),
        ("file_path", text(reference.file_path.as_deref().unwrap_or(""))),
        ("language", text(reference.language.map_or("unknown", |language| language.as_str()))),
    ])
}
