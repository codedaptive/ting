//! `count_bundle`: add one file's outcome to a build's result.

use crate::result_outcome::result_outcome;
use crate::file_bundle::FileBundle;
use crate::file_outcome::FileOutcome;
use index_data::IndexResult;
use shared_model::ExtractionResult;

/// Counts `bundle` under its outcome and appends its errors and warnings to `result.errors`. An oversize file is
/// classified by `result_outcome` on its nodeless result, so it counts indexed in a file-level language and skipped
/// otherwise. Row counts are not touched: they come from what the store reports it wrote.
pub fn count_bundle(result: &mut IndexResult<impl Sized>, bundle: &FileBundle) {
    match counted_outcome(bundle) {
        FileOutcome::Indexed | FileOutcome::Oversize => result.files_indexed += 1, // `counted_outcome` never yields Oversize
        FileOutcome::Unsupported => result.files_unsupported += 1,
        FileOutcome::Skipped | FileOutcome::Empty => result.files_skipped += 1,
        FileOutcome::Deferred | FileOutcome::Failed | FileOutcome::ReadError | FileOutcome::Errored => result.files_errored += 1,
    }
    result.errors.extend(bundle.errors.iter().cloned());
}

/// The outcome `bundle` counts under: its own, except an oversize file, which takes the fork's result precedence
/// (`4fdda779`, `src/extraction/index.ts:2702-2721`) applied to its result of no nodes and its errors.
fn counted_outcome(bundle: &FileBundle) -> FileOutcome {
    if bundle.outcome != FileOutcome::Oversize {
        return bundle.outcome;
    }
    // An oversize bundle always carries its record (`recorded_bundle`); without one there is no language to
    // classify by, so it counts skipped.
    let Some(record) = &bundle.record else {
        return FileOutcome::Skipped;
    };
    result_outcome(record.language, &ExtractionResult { errors: bundle.errors.clone(), ..ExtractionResult::default() })
}
