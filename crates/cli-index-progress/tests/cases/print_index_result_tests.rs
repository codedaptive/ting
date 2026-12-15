use cli_index_progress::print_index_result;
use ::cli_support_terminal::ASCII_GLYPHS;
use ::shared_model::ExtractionError;
use ::shared_model::Severity;
use index_data::IndexResult;
use index_data::IndexTimings;
use index_data::ResolutionOutcome;
use std::io::{self, Write};

fn result() -> IndexResult {
    IndexResult { success: true, cancelled: false, files_discovered: 0, files_skipped_unsupported: None, top_unsupported_extensions: None, files_indexed: 0,
        files_unsupported: 0, files_skipped: 0, files_errored: 0, nodes_created: 0,
        edges_created: 0, references_stored: 0, errors: vec![],
        resolution: ResolutionOutcome::NotRun { reason: String::new() },
        timings: IndexTimings::default(), warnings: vec![] }
}
fn error(code: &str, severity: Severity, message: &str) -> ExtractionError {
    ExtractionError { code: Some(code.into()), severity, message: message.into(),
        file_path: Some("src/a.py".into()), line: None, column: None }
}
/// The plain-style output as text.
fn text(r: &IndexResult, project: bool) -> String {
    let mut out = Vec::new();
    print_index_result(r, project, cli_index_progress::LogStyle::Plain, &ASCII_GLYPHS, &mut out).unwrap();
    String::from_utf8(out).unwrap()
}

#[test]
fn failed_lock_is_never_reported_as_an_empty_project() {
    let mut r = result(); r.success = false;
    assert_eq!(text(&r, false), "[ERR] Indexing failed - no further details available\n");
    r.errors.push(error("writer_lock", Severity::Error, "another writer"));
    assert_eq!(text(&r, false), "[ERR] another writer\n");
}

#[test]
fn reports_counts_warnings_and_ordered_error_breakdown() {
    let mut r = result(); r.files_indexed = 1234; r.files_errored = 2;
    r.nodes_created = 2345; r.edges_created = 3; r.timings.total_ms = 1500.0;
    r.errors = vec![error("read_error", Severity::Error, "read"),
        error("parse_error", Severity::Warning, "warning"),
        error("parse_error", Severity::Error, "parse"),
        error("index_partial", Severity::Warning, "partial")];
    let t = text(&r, true);
    assert!(t.contains("Indexed 1,234 files (2 could not be parsed)\n"));
    assert!(t.contains("2,345 nodes, 3 edges in 1.5s\n"));
    assert!(t.contains("[!] warning\n[!] partial\n"));
    assert!(t.contains("Error breakdown\n1 files could not be read\n1 files failed to parse\n"));
    assert!(t.contains("See .ccting/errors.log for details"));
    assert!(t.contains("The index is fully usable - only the failed files are missing."));
}

#[test]
fn empty_unsupported_and_all_error_projects_are_distinct() {
    let mut r = result();
    assert_eq!(text(&r, false), "[!] No files found to index\n");
    r.files_unsupported = 20;
    assert!(text(&r, false).contains("No supported source files found - 20 file(s) present"));
    assert!(text(&r, false).contains("Ting is inactive for this workspace"));
    r.files_errored = 2;
    assert!(text(&r, false).contains("Indexing failed - all 2 files had errors"));
}

#[test]
fn salvaged_source_is_visible_even_without_hard_errors() {
    let mut r = result(); r.files_indexed = 4;
    r.errors = (0..4).map(|_| error("salvaged_stripped", Severity::Warning, "salvaged")).collect();
    let t = text(&r, true);
    assert!(t.contains("4 file(s) indexed from comment-stripped source"));
    assert!(t.contains("(src/a.py, src/a.py, src/a.py, ...)"));
    assert!(t.contains("See .ccting/errors.log for details"));
}

fn entry(code: Option<&str>, severity: Severity, message: &str, file: Option<&str>) -> ExtractionError {
    ExtractionError { code: code.map(Into::into), severity, message: message.into(),
        file_path: file.map(Into::into), line: None, column: None }
}
fn indexed(files: usize) -> IndexResult {
    let mut r = result(); r.files_indexed = files; r
}
fn salvaged(names: &[&str]) -> Vec<ExtractionError> {
    names.iter().copied()
        .map(|name| entry(Some("salvaged_stripped"), Severity::Warning, "salvaged", Some(name)))
        .collect()
}
/// A sink that counts the writes it takes and refuses every write from index `from` onward.
struct Refusing { writes: usize, from: usize }
impl Write for Refusing {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let index = self.writes;
        self.writes += 1;
        if index >= self.from { return Err(io::Error::other("sink refused the write")); }
        Ok(buf.len())
    }
    fn flush(&mut self) -> io::Result<()> { Ok(()) }
}
/// Indexed with errors, warnings of every kind, and salvage; the input order is not the print order.
fn mixed() -> IndexResult {
    let mut r = result();
    r.files_indexed = 1234; r.files_errored = 2; r.nodes_created = 2345; r.edges_created = 3;
    r.timings.total_ms = 1500.0;
    r.errors = vec![
        entry(Some("read_error"), Severity::Error, "read failed", Some("src/a.py")),
        entry(Some("salvaged_stripped"), Severity::Warning, "salvaged", Some("src/s1.py")),
        entry(Some("index_partial"), Severity::Warning, "partial one", None),
        entry(Some("parse_error"), Severity::Warning, "parse warn", Some("src/p.py")),
        entry(Some("parse_error"), Severity::Error, "parse failed", Some("src/q.py")),
        entry(Some("salvaged_stripped"), Severity::Warning, "salvaged", Some("src/s2.py")),
    ];
    r
}

#[path = "recovery_groups.rs"]
mod recovery_groups;
#[path = "recovery_output.rs"]
mod recovery_output;
