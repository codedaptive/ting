use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use super::extract_from_source::extract_from_source;
use super::kernel_error_outcome::kernel_error_outcome;
use super::read_error_entry::read_error_entry;
use super::recorded_bundle::recorded_bundle;
use super::result_outcome::result_outcome;
use super::unrecorded_bundle::unrecorded_bundle;
use super::{kernel_error_entry, FileBundle, FileOutcome};
use ::extract_base::ExtractCancel;
use ::source_files::detect_language;
use ::source_files::indexed_text;
use ::shared::{FileSource, FileSourceError};
use ::source_files::read_bounded_source_with;
use ::source_files::size_exceeded_error;
use ::resolve::frameworks::FrameworkResolver;
use ::shared::ExtractionResult;
use ::shared::Language;

pub(crate) fn extract_one_with(
    files: &dyn FileSource,
    root: &Path,
    file_path: &str,
    overrides: &HashMap<String, Language>,
    indexed_at: i64,
    frameworks: &[Arc<dyn FrameworkResolver>],
    cancel: &ExtractCancel,
) -> FileBundle {
    let source = match read_bounded_source_with(files, &root.join(file_path)) {
        Ok(source) => source,
        Err(err) => {
            let text = match err {
                FileSourceError::Io(text) => text,
                other => other.to_string(),
            };
            return unrecorded_bundle(
                file_path,
                FileOutcome::ReadError,
                vec![read_error_entry(file_path, &std::io::Error::other(text))],
            );
        }
    };
    let Some(text) = indexed_text(file_path, &source) else {
        return unrecorded_bundle(file_path, FileOutcome::Skipped, Vec::new());
    };
    let language = detect_language(file_path, Some(&text), Some(overrides), Some(root));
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
        match extract_from_source(file_path, &text, language, frameworks, cancel) {
            Ok(result) => (result_outcome(language, &result), result),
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
