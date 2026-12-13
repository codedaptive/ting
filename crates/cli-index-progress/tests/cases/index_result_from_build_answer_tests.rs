use cli_index_progress::index_result_from_build_answer;
use index_data::{IndexResult as BuildAnswer, IndexTimings, ResolutionOutcome as WireResolution};
use ::index::{IndexResult, ResolutionOutcome};
use ::shared::{ExtractionError, Severity};

fn error() -> ExtractionError {
    ExtractionError {
        message: "unexpected token".into(), file_path: Some("a.py".into()), line: Some(3), column: Some(7),
        severity: Severity::Error, code: Some("parse".into()),
    }
}

fn answer(success: bool, cancelled: bool, resolution_error: Option<&str>) -> BuildAnswer {
    BuildAnswer {
        success, cancelled, files_discovered: 9, files_indexed: 5, files_unsupported: 2, files_skipped: 1,
        files_errored: 1, nodes_created: 40, edges_created: 31, references_stored: 12, errors: vec![error()],
        files_skipped_unsupported: None, top_unsupported_extensions: None,
        resolution: match resolution_error {
            Some(error) => WireResolution::Failed { error: error.into() },
            None => WireResolution::NotRun { reason: String::new() },
        },
        timings: IndexTimings { total_ms: 1250.5, ..Default::default() }, warnings: vec!["sidecar down".into()],
    }
}

fn result(success: bool, cancelled: bool, resolution: ResolutionOutcome) -> IndexResult {
    IndexResult {
        success, cancelled, files_discovered: 9, files_skipped_unsupported: None, top_unsupported_extensions: None,
        files_indexed: 5, files_unsupported: 2, files_skipped: 1, files_errored: 1, nodes_created: 40,
        edges_created: 31, references_stored: 12, errors: vec![error()], resolution,
        timings: IndexTimings { scan_ms: 0.0, extract_ms: 0.0, write_ms: 0.0, resolve_ms: 0.0, total_ms: 1250.5 },
        warnings: vec!["sidecar down".into()],
    }
}

#[test]
fn a_build_answer_is_the_index_result_the_summary_prints() {
    let not_reported = || ResolutionOutcome::NotRun { reason: "the builder's answer does not report resolution".into() };
    let rows = [
        ("a successful build", answer(true, false, None), result(true, false, not_reported())),
        ("a cancelled build", answer(false, true, None), result(false, true, not_reported())),
        ("a failed resolution", answer(false, false, Some("disk I/O error")),
            result(false, false, ResolutionOutcome::Failed { error: "disk I/O error".into() })),
    ];
    for (name, answer, expected) in rows {
        assert_eq!(index_result_from_build_answer(&answer), expected, "{name}");
    }
}
