//! Match the fork's no-parser result when set_language rejects the grammar:
//! src/extraction/tree-sitter.ts:982-997 at f2b04c92.

use ::shared_model::ExtractionError;
use ::shared_model::ExtractionResult;
use ::shared_model::Language;
use ::shared_model::Severity;

pub fn parser_error_result(path: &str, language: Language) -> ExtractionResult {
    ExtractionResult {
        errors: vec![ExtractionError {
            message: format!("Failed to get parser for language: {}", language.as_str()),
            file_path: Some(path.to_string()),
            line: None,
            column: None,
            severity: Severity::Error,
            code: Some("parser_error".into()),
        }],
        ..ExtractionResult::default()
    }
}
