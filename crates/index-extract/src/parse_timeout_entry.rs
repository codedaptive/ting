//! `parse_timeout_entry`: the error a file gets when its extraction was abandoned.

use std::time::Duration;

use shared_model::{ExtractionError, Severity};

/// The fork's entry for a parse that got no result in its whole window: `onHardTimeout` rejects it with
/// "Parse timed out after {totalMs}ms" (`4fdda779`, `src/extraction/parse-pool.ts`:517), and `recordParseFailure`
/// stores that message as a `parse_error` error on the file (`src/extraction/index.ts`:2725-2738). `after` is
/// written in whole milliseconds.
pub(crate) fn parse_timeout_entry(file_path: &str, after: Duration) -> ExtractionError {
    ExtractionError {
        message: format!("Parse timed out after {}ms", after.as_millis()),
        file_path: Some(file_path.to_string()),
        line: None,
        column: None,
        severity: Severity::Error,
        code: Some("parse_error".to_string()),
    }
}
