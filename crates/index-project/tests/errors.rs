use ::shared::test_support::TempDir;
use shared_model::ExtractionError;
use shared_model::Severity;
use index_project::update_index_error_log;
use index_types::IndexResult;
use index_data::IndexTimings;
use index_types::ResolutionOutcome;

fn result(errors: Vec<ExtractionError>, hard: usize) -> IndexResult {
    IndexResult {
        success: true,
        cancelled: false,
        files_discovered: 1,
        files_skipped_unsupported: None,
        top_unsupported_extensions: None,
        files_indexed: 1,
        files_unsupported: 0,
        files_skipped: 0,
        files_errored: hard,
        nodes_created: 0,
        edges_created: 0,
        references_stored: 0,
        errors,
        resolution: ResolutionOutcome::NotRun { reason: String::new() },
        timings: IndexTimings::default(),
        warnings: vec![],
    }
}

fn error(file: Option<&str>, severity: Severity, code: &str, message: &str) -> ExtractionError {
    ExtractionError {
        file_path: file.map(str::to_owned),
        severity,
        code: Some(code.into()),
        message: message.into(),
        line: None,
        column: None,
    }
}

#[test]
fn groups_hard_errors_in_discovery_order_and_drops_stale_logs_on_clean_runs() {
    let tmp = TempDir::new("index-error-log");
    let r = result(
        vec![
            error(Some("b.py"), Severity::Error, "read_error", "first"),
            error(None, Severity::Error, "other", "project error"),
            error(Some("a.py"), Severity::Error, "read_error", "second"),
            error(Some("b.py"), Severity::Error, "parse_error", "third"),
            error(Some("c.py"), Severity::Warning, "parse_error", "warning"),
        ],
        3,
    );
    update_index_error_log(&tmp.path, &r, 0).unwrap();
    let log = std::fs::read_to_string(tmp.join("errors.log")).unwrap();
    assert!(log.contains("2 files with errors"));
    let entries: Vec<_> = log.lines().filter(|line| line.contains(".py") || line.contains("project error")).collect();
    assert_eq!(entries, ["b.py: first", "b.py: third", "a.py: second", "project error"]);
    assert!(!log.contains("warning"));
    // A salvage warning keeps a log but contributes no hard errors.
    let r = result(vec![error(Some("a.py"), Severity::Warning, "salvaged_stripped", "stripped")], 0);
    update_index_error_log(&tmp.path, &r, 0).unwrap();
    assert!(std::fs::read_to_string(tmp.join("errors.log")).unwrap().contains("0 files with errors"));
    update_index_error_log(&tmp.join("missing"), &r, 0).unwrap();
    assert!(!tmp.join("missing").exists());
    update_index_error_log(&tmp.path, &result(vec![], 0), 0).unwrap();
    assert!(!tmp.join("errors.log").exists());
}

#[test]
fn a_failed_run_without_indexed_files_only_replaces_the_log_for_hard_errors() {
    let tmp = TempDir::new("index-error-log-failed");
    std::fs::write(tmp.join("errors.log"), "previous log").unwrap();
    for (hard, expected) in [(0, "previous log"), (1, "a.py: boom")] {
        let r = IndexResult {
            success: false,
            files_indexed: 0,
            ..result(vec![error(Some("a.py"), Severity::Error, "read_error", "boom")], hard)
        };
        update_index_error_log(&tmp.path, &r, 0).unwrap();
        let log = std::fs::read_to_string(tmp.join("errors.log")).unwrap();
        assert!(log.contains(expected), "{log}");
    }
}
