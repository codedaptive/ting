use ::shared::FileRecord;

use super::read::{integer, json, parsed, text};
use super::{ColumnSource, RowError};

pub(crate) fn health_file_from_row(row: &impl ColumnSource) -> Result<FileRecord, RowError> {
    Ok(FileRecord {
        path: text(row, "path")?,
        language: parsed(row, "language")?,
        node_count: integer(row, "node_count")?,
        errors: json(row, "errors"),
        content_hash: String::new(),
        size: 0,
        modified_at: 0,
        indexed_at: 0,
        generated: None,
        test_level: None,
        reads_env: None,
    })
}
