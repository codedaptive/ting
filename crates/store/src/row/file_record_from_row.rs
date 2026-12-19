//! `file_record_from_row`: a `files` row as a `FileRecord` (the fork's `rowToFileRecord`).

use super::column_source::ColumnSource;
use super::read::{flag, integer, json, optional_text, parsed, text};
use super::row_error::RowError;
use ::shared::FileRecord;

/// The `FileRecord` a `files` row holds. `generated` reads as `Some(true)` only for 1. A row without the column
/// reads as `Some(false)`, as the fork reads it. `errors` reads as `None` when NULL,
/// empty or not a JSON list of extraction errors.
pub fn file_record_from_row<R: ColumnSource + ?Sized>(row: &R) -> Result<FileRecord, RowError> {
    Ok(FileRecord {
        path: text(row, "path")?,
        content_hash: text(row, "content_hash")?,
        language: parsed(row, "language")?,
        size: integer(row, "size")?,
        modified_at: integer(row, "modified_at")?,
        indexed_at: integer(row, "indexed_at")?,
        node_count: integer(row, "node_count")?,
        errors: json(row, "errors"),
        generated: Some(flag(row, "generated")),
        test_level: optional_text(row, "test_level")?,
        reads_env: None,
    })
}
