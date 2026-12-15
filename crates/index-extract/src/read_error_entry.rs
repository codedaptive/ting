//! Diagnostic for a file that could not be read.

use shared_model::{ExtractionError, Severity};
use std::io;

/// The fork's `read_error` entry for a file it could not read.
pub(super) fn read_error_entry(file_path: &str, err: &io::Error) -> ExtractionError {
    ExtractionError {
        message: format!("Failed to read file: {err}"),
        file_path: Some(file_path.to_string()),
        line: None,
        column: None,
        severity: Severity::Error,
        code: Some("read_error".to_string()),
    }
}
