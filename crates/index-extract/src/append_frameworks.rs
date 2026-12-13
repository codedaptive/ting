//! Append framework contributions and extraction-failure warnings to the language result.

use std::sync::Arc;

use crate::framework_reference::framework_reference;
use ::resolve::frameworks::{extract_frameworks, FrameworkResolver};
use ::shared::{ExtractionError, ExtractionResult, Language, Severity};

/// Append nodes, converted references and failure warnings in their supplied order, as in the fork's
/// framework block (`4fdda779`, `src/extraction/tree-sitter.ts`:10269-10284). Language contributions stay
/// intact, including edges and duration; each framework failure adds a warning without discarding other output.
pub(crate) fn append_frameworks(
    result: &mut ExtractionResult,
    file_path: &str,
    content: &str,
    language: Language,
    frameworks: &[Arc<dyn FrameworkResolver>],
) {
    let added = extract_frameworks(file_path, content, language, frameworks);
    result.nodes.extend(added.nodes);
    result.unresolved_references.extend(added.references.into_iter().map(framework_reference));
    result.errors.extend(added.failures.into_iter().map(|(name, message)| ExtractionError {
        message: format!("Framework extractor '{name}' failed: {message}"),
        file_path: Some(file_path.to_string()),
        line: None,
        column: None,
        severity: Severity::Warning,
        code: None,
    }));
}
