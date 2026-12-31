// codechi:test rit
use super::BuildAnswer;
use ::index::{new_index_result, IndexResult, ResolutionOutcome};
use ::shared::{ExtractionError, Severity};

/// A result with every count set to a distinct value, and `resolution` as given.
fn result(resolution: ResolutionOutcome) -> IndexResult {
    let mut result = new_index_result(9, 1.5);
    result.success = true;
    result.cancelled = true;
    result.files_skipped_unsupported = Some(4);
    result.files_indexed = 5;
    result.files_unsupported = 1;
    result.files_skipped = 2;
    result.files_errored = 3;
    result.nodes_created = 40;
    result.edges_created = 30;
    result.references_stored = 20;
    result.errors = vec![error()];
    result.resolution = resolution;
    result.timings.total_ms = 12.5;
    result.warnings = vec!["search sidecar: open failed".into()];
    result
}

fn error() -> ExtractionError {
    ExtractionError {
        message: "parse failed".into(),
        file_path: Some("src/a.rs".into()),
        line: Some(3),
        column: None,
        severity: Severity::Error,
        code: None,
    }
}

/// The answer `result` must map to, written out by hand, with `resolution_error` as given.
fn expected(resolution_error: Option<&str>) -> BuildAnswer {
    BuildAnswer {
        success: true,
        cancelled: true,
        files_discovered: 9,
        files_indexed: 5,
        files_unsupported: 1,
        files_skipped: 2,
        files_errored: 3,
        nodes_created: 40,
        edges_created: 30,
        references_stored: 20,
        errors: vec![error()],
        resolution_error: resolution_error.map(str::to_string),
        total_ms: 12.5,
        warnings: vec!["search sidecar: open failed".into()],
    }
}

#[test]
fn a_build_result_maps_field_for_field_and_only_a_failed_resolution_gives_an_error() {
    let rows = [
        ("failed", ResolutionOutcome::Failed { error: "database is locked".into() }, Some("database is locked")),
        ("ran", ResolutionOutcome::Ran(Default::default()), None),
        ("not run", ResolutionOutcome::NotRun { reason: "cancelled".into() }, None),
    ];
    for (name, resolution, resolution_error) in rows {
        assert_eq!(BuildAnswer::from(&result(resolution)), expected(resolution_error), "{name}");
    }
}
