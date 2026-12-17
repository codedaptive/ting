// codechi:test rit
use super::update_index_error_log;
use ::shared::test_support::TempDir;
use ::shared::ExtractionError;
use ::shared::Severity;
use crate::IndexResult;
use crate::IndexTimings;
use crate::ResolutionOutcome;

fn result(errors: Vec<ExtractionError>, hard: usize) -> IndexResult {
    IndexResult { success: true, cancelled: false, files_discovered: 1, files_skipped_unsupported: None, top_unsupported_extensions: None, files_indexed: 1,
        files_unsupported: 0, files_skipped: 0, files_errored: hard, nodes_created: 0,
        edges_created: 0, references_stored: 0, errors,
        resolution: ResolutionOutcome::NotRun { reason: String::new() },
        timings: IndexTimings::default(), warnings: vec![] }
}
fn error(file: Option<&str>, severity: Severity, code: &str, message: &str) -> ExtractionError {
    ExtractionError { file_path: file.map(str::to_owned), severity, code: Some(code.into()),
        message: message.into(), line: None, column: None }
}
#[test]
fn groups_hard_errors_in_discovery_order_and_drops_stale_logs_on_clean_runs() {
    let tmp = TempDir::new("index-error-log");
    let r = result(vec![error(Some("b.py"), Severity::Error, "read_error", "first"),
        error(None, Severity::Error, "other", "project error"),
        error(Some("a.py"), Severity::Error, "read_error", "second"),
        error(Some("b.py"), Severity::Error, "parse_error", "third"),
        error(Some("c.py"), Severity::Warning, "parse_error", "warning")], 3);
    update_index_error_log(&tmp.path, &r, 0).unwrap();
    assert_eq!(std::fs::read_to_string(tmp.join("errors.log")).unwrap(),
        "Ting Error Log - 1970-01-01T00:00:00.000Z\n2 files with errors\n\nb.py: first\nb.py: third\na.py: second\nproject error\n");
    update_index_error_log(&tmp.path, &result(vec![], 0), 0).unwrap();
    assert!(!tmp.join("errors.log").exists());
}
#[test]
fn salvage_retains_the_forks_error_only_log_and_missing_data_dir_is_not_created() {
    let tmp = TempDir::new("index-error-log-warning");
    let r = result(vec![error(Some("a.py"), Severity::Warning, "salvaged_stripped", "stripped")], 0);
    update_index_error_log(&tmp.path, &r, 0).unwrap();
    assert!(std::fs::read_to_string(tmp.join("errors.log")).unwrap().contains("0 files with errors"));
    update_index_error_log(&tmp.join("missing"), &r, 0).unwrap();
    assert!(!tmp.join("missing").exists());
}
#[test]
fn a_failed_run_that_indexed_nothing_leaves_the_existing_log_alone() {
    let tmp = TempDir::new("index-error-log-failed");
    std::fs::write(tmp.join("errors.log"), "previous log\n").unwrap();
    let r = IndexResult { success: false, files_indexed: 0, ..result(vec![error(Some("a.py"), Severity::Error, "read_error", "x")], 0) };
    update_index_error_log(&tmp.path, &r, 0).unwrap();
    assert_eq!(std::fs::read_to_string(tmp.join("errors.log")).unwrap(), "previous log\n");
}
#[test]
fn a_failed_run_with_hard_errors_still_writes_its_log() {
    let tmp = TempDir::new("index-error-log-hard");
    let r = IndexResult { success: false, files_indexed: 0, ..result(vec![error(Some("a.py"), Severity::Error, "read_error", "boom")], 1) };
    update_index_error_log(&tmp.path, &r, 0).unwrap();
    assert_eq!(std::fs::read_to_string(tmp.join("errors.log")).unwrap(),
        "Ting Error Log - 1970-01-01T00:00:00.000Z\n1 files with errors\n\na.py: boom\n");
}
#[test]
fn the_header_stamps_the_run_time_as_iso_utc_with_milliseconds() {
    let tmp = TempDir::new("index-error-log-time");
    let r = result(vec![error(Some("a.py"), Severity::Error, "read_error", "boom")], 1);
    update_index_error_log(&tmp.path, &r, 1_700_000_000_123).unwrap();
    assert!(std::fs::read_to_string(tmp.join("errors.log")).unwrap()
        .starts_with("Ting Error Log - 2023-11-14T22:13:20.123Z\n"));
}
#[test]
fn an_empty_file_path_counts_as_no_file_and_its_message_follows_the_grouped_files() {
    let tmp = TempDir::new("index-error-log-empty-path");
    let r = result(vec![error(Some(""), Severity::Error, "other", "empty path"),
        error(Some("a.py"), Severity::Error, "read_error", "x")], 2);
    update_index_error_log(&tmp.path, &r, 0).unwrap();
    assert_eq!(std::fs::read_to_string(tmp.join("errors.log")).unwrap(),
        "Ting Error Log - 1970-01-01T00:00:00.000Z\n1 files with errors\n\na.py: x\nempty path\n");
}
