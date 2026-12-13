//! `timed_out_bundle`: the bundle a cold build records for a file whose extraction was abandoned.

use std::collections::HashMap;
use std::path::Path;
use std::time::Duration;

use crate::read_error_entry::read_error_entry;
use crate::recorded_bundle::recorded_bundle;
use crate::unrecorded_bundle::unrecorded_bundle;
use crate::parse_timeout_entry::parse_timeout_entry;
use crate::file_bundle::FileBundle;
use crate::file_outcome::FileOutcome;
use ::shared::{ExtractionResult, Language};
use ::source_files::detect_language;
use ::source_files_limits::read_bounded_source;
use ::source_model::indexed_text;

/// The fork's `recordParseFailure` -> `storeResult` for a timed-out parse (`4fdda779`, `src/extraction/index.ts`:
/// 2725-2738): the file at `root`/`file_path` is read and its language detected as `extract_one` does, and it is
/// recorded with its text, no nodes and `parse_timeout_entry(file_path, after)`, counted errored. A file that
/// cannot be read now gives `extract_one`'s unrecorded `ReadError` bundle, and one that is not text to index its
/// `Skipped` bundle.
pub fn timed_out_bundle(
    root: &Path,
    file_path: &str,
    overrides: &HashMap<String, Language>,
    indexed_at: i64,
    after: Duration,
) -> FileBundle {
    let source = match read_bounded_source(&root.join(file_path)) {
        Ok(source) => source,
        Err(err) => return unrecorded_bundle(file_path, FileOutcome::ReadError, vec![read_error_entry(file_path, &err)]),
    };
    let Some(text) = indexed_text(file_path, &source) else {
        return unrecorded_bundle(file_path, FileOutcome::Skipped, Vec::new());
    };
    let language = detect_language(file_path, Some(&text), Some(overrides), Some(root));
    let result = ExtractionResult {
        errors: vec![parse_timeout_entry(file_path, after)],
        ..ExtractionResult::default()
    };
    let bundle = recorded_bundle(file_path, &text, language, &source.stat, FileOutcome::Errored, result, indexed_at);
    FileBundle { text: Some(text), ..bundle }
}
