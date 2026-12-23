use super::WorkerBuilt;
use ::index::{IndexResult, IndexTimings, ResolutionOutcome};

impl From<WorkerBuilt> for IndexResult {
    fn from(built: WorkerBuilt) -> Self {
        let answer = built.answer;
        Self {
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
            errors: answer.errors,
            resolution: match (answer.resolution_error, built.not_run_reason) {
                (Some(error), _) => ResolutionOutcome::Failed { error },
                (None, Some(reason)) => ResolutionOutcome::NotRun { reason },
                (None, None) => ResolutionOutcome::Ran(Default::default()),
            },
            timings: IndexTimings { total_ms: answer.total_ms, ..Default::default() },
            warnings: answer.warnings,
        }
    }
}
