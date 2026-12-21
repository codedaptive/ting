// codechi:test zut
use ::index::{IndexResult, IndexTimings, ResolutionOutcome};
use ::shared::{ExtractionError, Severity};

pub(super) fn result(resolution: ResolutionOutcome) -> IndexResult {
    IndexResult {
        success: matches!(resolution, ResolutionOutcome::Ran(_)),
        cancelled: matches!(resolution, ResolutionOutcome::NotRun { .. }),
        files_discovered: 10,
        files_skipped_unsupported: None,
        top_unsupported_extensions: None,
        files_indexed: 4,
        files_unsupported: 3,
        files_skipped: 2,
        files_errored: 1,
        nodes_created: 7,
        edges_created: 6,
        references_stored: 5,
        errors: vec![ExtractionError {
            message: "parse".into(), file_path: Some("a.rs".into()), line: Some(2),
            column: None, severity: Severity::Error, code: None,
        }],
        resolution,
        timings: IndexTimings { total_ms: 12.5, ..Default::default() },
        warnings: vec!["sidecar".into()],
    }
}
