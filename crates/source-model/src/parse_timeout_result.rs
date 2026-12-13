//! `parse_timeout_result`: what indexing stores for a file whose parse ran past its budget.

use super::parse_timeout_message;
use shared_model::ExtractionError;
use shared_model::ExtractionResult;
use shared_model::Severity;

/// The fork's `parseTimeoutResult` (`src/extraction/parse-budget.ts`): no symbols and one `parse_error`, with the
/// budget as the duration.
pub fn parse_timeout_result(file_path: &str, budget_ms: u32) -> ExtractionResult {
    ExtractionResult {
        errors: vec![ExtractionError {
            message: parse_timeout_message(budget_ms),
            file_path: Some(file_path.to_string()),
            line: None,
            column: None,
            severity: Severity::Error,
            code: Some("parse_error".to_string()),
        }],
        duration_ms: f64::from(budget_ms),
        ..ExtractionResult::default()
    }
}
