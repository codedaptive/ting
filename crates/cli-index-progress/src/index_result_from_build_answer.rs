//! A builder's `BuildAnswer` as the `IndexResult` the CLI's summary printer reads.

use index_data::{IndexResult as BuildAnswer, IndexTimings, ResolutionOutcome as WireResolution};
use ::index::{IndexResult, ResolutionOutcome};

/// `answer`'s counts, errors, warnings, success and cancellation as an `IndexResult`. The wire keeps only the
/// build's total time, so every other timing is 0. A `resolution_error` is `ResolutionOutcome::Failed`; without
/// one, the answer does not say whether resolution ran (it never carries `StoreResolution`'s stats, which `Ran`
/// would need invented), so the outcome is `NotRun` with a reason saying so; `print_index_result` reads neither.
/// The unsupported-extension tally is not on the wire, so it is absent.
pub fn index_result_from_build_answer(answer: &BuildAnswer) -> IndexResult {
    let resolution = match &answer.resolution {
        WireResolution::Failed { error } => ResolutionOutcome::Failed { error: error.clone() },
        _ => ResolutionOutcome::NotRun { reason: "the builder's answer does not report resolution".to_string() },
    };
    IndexResult {
        success: answer.success,
        cancelled: answer.cancelled,
        files_discovered: answer.files_discovered,
        files_skipped_unsupported: None,
        top_unsupported_extensions: None,
        files_indexed: answer.files_indexed,
        files_unsupported: answer.files_unsupported,
        files_skipped: answer.files_skipped,
        files_errored: answer.files_errored,
        nodes_created: answer.nodes_created,
        edges_created: answer.edges_created,
        references_stored: answer.references_stored,
        errors: answer.errors.clone(),
        resolution,
        timings: IndexTimings { total_ms: answer.timings.total_ms, ..IndexTimings::default() },
        warnings: answer.warnings.clone(),
    }
}
