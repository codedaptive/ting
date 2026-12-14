//! `extract_one`: read, hash and extract one file into a `FileBundle`, stopped by a cancel token.

use std::collections::HashMap;
use std::path::Path;

use crate::append_frameworks::append_frameworks;
use crate::kernel_error_outcome::kernel_error_outcome;
use crate::read_error_entry::read_error_entry;
use crate::recorded_bundle::recorded_bundle;
use crate::result_outcome::result_outcome;
use crate::unrecorded_bundle::unrecorded_bundle;
use crate::kernel_error_entry::kernel_error_entry;
use crate::file_bundle::FileBundle;
use crate::file_outcome::FileOutcome;
use extract_base_control::KernelError;
use source_api::SourceAccess;
use ::source_model::indexed_text;
use ::source_model::size_exceeded_error;
use resolve_framework_api::FrameworkExtractionResult;
use shared_model::ExtractionResult;
use shared_model::Language;

/// Read a bounded source and parse its indexed text. Attach framework output only after a successful parse.
/// Record errors on the file unless the read failed or the source is a video.
pub fn extract_one(
    sources: &dyn SourceAccess,
    root: &Path,
    file_path: &str,
    overrides: &HashMap<String, Language>,
    indexed_at: i64,
    frameworks: impl FnOnce(&str, &str, Language) -> FrameworkExtractionResult,
    parse: impl FnOnce(&str, &str, Language) -> Result<ExtractionResult, KernelError>,
) -> FileBundle {
    let source = match sources.read_bounded_source(&root.join(file_path)) {
        Ok(source) => source,
        Err(err) => return unrecorded_bundle(file_path, FileOutcome::ReadError, vec![read_error_entry(file_path, &err)]),
    };
    let Some(text) = indexed_text(file_path, &source) else {
        return unrecorded_bundle(file_path, FileOutcome::Skipped, Vec::new());
    };
    let language = sources.detect_language(root, file_path, Some(&text), Some(overrides));
    let (outcome, result) = if source.bytes.is_none() {
        let errors = vec![size_exceeded_error(file_path, source.stat.size)];
        (
            FileOutcome::Oversize,
            ExtractionResult {
                errors,
                ..ExtractionResult::default()
            },
        )
    } else {
        match parse(file_path, &text, language) {
            Ok(mut result) => {
                append_frameworks(&mut result, file_path, frameworks(file_path, &text, language));
                (result_outcome(language, &result), result)
            }
            Err(err) => {
                let errors = vec![kernel_error_entry(file_path, &err)];
                (
                    kernel_error_outcome(&err),
                    ExtractionResult {
                        errors,
                        ..ExtractionResult::default()
                    },
                )
            }
        }
    };
    let bundle = recorded_bundle(file_path, &text, language, &source.stat, outcome, result, indexed_at);
    FileBundle { text: Some(text), ..bundle }
}
