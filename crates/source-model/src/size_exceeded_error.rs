//! `size_exceeded_error`: the warning recorded for a file over the size limit.

use shared_model::ExtractionError;
use shared_model::Severity;
use source_data::MAX_SOURCE_FILE_SIZE_BYTES;

/// The fork's `size_exceeded` warning, word for word: such a file is stored with this error and no nodes, a skip
/// marker that stops every sync from retrying it.
pub fn size_exceeded_error(file_path: &str, size: u64) -> ExtractionError {
    ExtractionError {
        message: format!("File exceeds max size ({size} > {MAX_SOURCE_FILE_SIZE_BYTES})"),
        file_path: Some(file_path.to_string()),
        line: None,
        column: None,
        severity: Severity::Warning,
        code: Some("size_exceeded".to_string()),
    }
}
