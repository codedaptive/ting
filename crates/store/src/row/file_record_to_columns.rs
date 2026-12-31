//! `file_record_to_columns`: a `FileRecord` as the values of a `files` row.

use super::row_error::RowError;
use super::sql_value::SqlValue;
use super::write::{flag, integer, json, optional_text, text};
use ::shared::FileRecord;

/// The `files` columns for `file`, as the fork writes them in its `INSERT INTO files (...)` upsert. `generated` is
/// always written, 1 or 0, so a file that loses its generation banner loses the flag. A size above `i64::MAX`
/// cannot be stored and is written as `i64::MAX`.
/// An error only when a JSON column cannot be encoded (`RowError::Unencodable`).
pub fn file_record_to_columns(
    file: &FileRecord,
) -> Result<Vec<(&'static str, SqlValue)>, RowError> {
    Ok(vec![
        ("path", text(&file.path)),
        ("content_hash", text(&file.content_hash)),
        ("language", text(file.language.as_str())),
        (
            "size",
            integer(i64::try_from(file.size).unwrap_or(i64::MAX)),
        ),
        ("modified_at", integer(file.modified_at)),
        ("indexed_at", integer(file.indexed_at)),
        ("node_count", integer(file.node_count)),
        ("errors", json("errors", file.errors.as_ref())?),
        ("generated", flag(file.generated)),
        ("test_level", optional_text(file.test_level.as_deref())),
    ])
}
