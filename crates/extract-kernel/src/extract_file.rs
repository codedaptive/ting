//! `extract_file`: one source file through the parsing kernel, decoded into the shared data model.

use super::extract_file_within;
use ::extract_base::KernelError;
use ::shared_model::ExtractionResult;
use ::shared_model::Language;
use ::source_files_limits::parse_timeout_ms;

/// `extract_file_within` with the base parse timeout from `CCTING_PARSE_TIMEOUT_MS` (else 10 s); see it for the
/// rest.
pub fn extract_file(file_path: &str, content: &str, language: Language) -> Result<ExtractionResult, KernelError> {
    extract_file_within(file_path, content, language, parse_timeout_ms())
}
