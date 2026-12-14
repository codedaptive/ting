//! `extract_one_with`: read, hash and extract one file into a `FileBundle`, stopped by a cancel token.

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use crate::extract_from_source::extract_from_source;
use crate::kernel_error_outcome::kernel_error_outcome;
use crate::read_error_entry::read_error_entry;
use crate::recorded_bundle::recorded_bundle;
use crate::result_outcome::result_outcome;
use crate::unrecorded_bundle::unrecorded_bundle;
use crate::kernel_error_entry::kernel_error_entry;
use crate::file_bundle::FileBundle;
use crate::file_outcome::FileOutcome;
use ::extract_base::ExtractCancel;
use ::source_files::detect_language;
use ::source_model::indexed_text;
use ::source_files_limits::read_bounded_source;
use ::source_model::size_exceeded_error;
use ::resolve_framework_api::FrameworkResolver;
use ::shared::ExtractionResult;
use ::shared::Language;

/// The fork's per-file step of `indexAll`, for the file at `root`/`file_path` (`file_path` root-relative and
/// `/`-separated, as discovery gives it). The file is read without holding more than the size limit, its indexed
/// text hashed, its language detected from the path and the text (`overrides` is the project's extension map), and
/// `extract_from_source` runs the language step with its walker fallback (the languages `::extract`'s
/// `walker_fallback` serves), stopped by `cancel`, then appends the given frameworks' nodes, references and failure
/// warnings (fork `4fdda779`, `src/extraction/index.ts`:2618-2622;
/// `src/extraction/tree-sitter.ts`:10238-10284). An unserved language is
/// recorded with no nodes and a `no_extractor` warning. Every outcome but `Skipped` and `ReadError` carries its
/// indexed text and a `FileRecord` stamped `indexed_at`, and every node gets `indexed_at` as its `updated_at` (the
/// decoder's own clock reading is replaced, so a build with a fixed clock is reproducible); every reference without
/// a file path or a language gets the file's (a cold build and a sync both write the bundle as made here). A file
/// whose extraction gave no result is recorded with no nodes and its error; a cancelled one is `Failed` with
/// `kernel_cancelled`. Sync retries an in-scope, readable `parser_error` or `kernel_cancelled` file even when its
/// bytes match, but other errors do not trigger a retry by themselves. A file's failure is in the bundle, never an
/// error of this function.
pub fn extract_one_with(
    root: &Path,
    file_path: &str,
    overrides: &HashMap<String, Language>,
    indexed_at: i64,
    frameworks: &[Arc<dyn FrameworkResolver>],
    cancel: &ExtractCancel,
) -> FileBundle {
    let source = match read_bounded_source(&root.join(file_path)) {
        Ok(source) => source,
        Err(err) => return unrecorded_bundle(file_path, FileOutcome::ReadError, vec![read_error_entry(file_path, &err)]),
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
