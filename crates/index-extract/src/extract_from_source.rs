//! Per-file language extraction followed by framework contributions.

use std::sync::Arc;

use crate::append_frameworks::append_frameworks;
use ::extract::extract_language_source_with;
use ::extract_base::{ExtractCancel, KernelError};
use ::resolve_framework_api::FrameworkResolver;
use ::shared::{ExtractionResult, Language};

/// Run the language step (`extract_language_source_with`, stopped by `cancel`), then append frameworks in the
/// supplied detection order, as the fork's `extractFromSource` does (`4fdda779`, `src/extraction/tree-sitter.ts`:10238-10284).
/// A language error, `KernelError::Cancelled` among them, returns unchanged without running frameworks; their input
/// is the original text.
pub(crate) fn extract_from_source(
    file_path: &str,
    content: &str,
    language: Language,
    frameworks: &[Arc<dyn FrameworkResolver>],
    cancel: &ExtractCancel,
) -> Result<ExtractionResult, KernelError> {
    let mut result = extract_language_source_with(file_path, content, language, cancel)?;
    append_frameworks(&mut result, file_path, content, language, frameworks);
    Ok(result)
}
