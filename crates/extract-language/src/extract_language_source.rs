//! Per-file language extraction with a walker fallback for supported kernel deferrals, under a token no caller sets.

use super::extract_language_source_with;
use extract_base_context::ExtractCancel;
use extract_base::KernelError;
use ::shared_model::{ExtractionResult, Language};

/// `extract_language_source_with` with a token no caller sets. A language hook in the grammar walker can still set
/// it (through `ctx.cancel`); that gives `Err(KernelError::Cancelled)`.
pub fn extract_language_source(
    file_path: &str,
    content: &str,
    language: Language,
) -> Result<ExtractionResult, KernelError> {
    extract_language_source_with(file_path, content, language, &ExtractCancel::new())
}
