// codechi:test rit
use super::print_index_result;
use ::cli_support::ASCII_GLYPHS;
use ::shared::ExtractionError;
use ::shared::Severity;
use ::index::IndexResult;
use ::index::IndexTimings;
use ::index::ResolutionOutcome;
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
    print_index_result(r, project, crate::index_support::LogStyle::Plain, &ASCII_GLYPHS, &mut out).unwrap();
    String::from_utf8(out).unwrap()
}

#[test]
fn clack_success_matches_the_fork_summary() {
    let mut r = result();
    r.files_indexed = 2852; r.nodes_created = 71913; r.edges_created = 235726;
    r.timings.total_ms = 1500.0;
    let mut out = Vec::new();
    print_index_result(&r, true, crate::index_support::LogStyle::Clack, &::cli_support::UNICODE_GLYPHS, &mut out).unwrap();
    assert_eq!(out, "│\n◆  Indexed 2,852 files\n│\n●  71,913 nodes, 235,726 edges in 1.5s\n".as_bytes());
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

#[test]
fn recovery_renderer_early_failure_reports_the_first_error_and_only_then_falls_back() {
    let mut r = result(); r.success = false;
    r.errors = vec![entry(Some("parse_error"), Severity::Warning, "parse warn", Some("a.py")),
        entry(Some("writer_lock"), Severity::Error, "first error", None),
        entry(Some("other"), Severity::Error, "second error", None)];
    assert_eq!(text(&r, false), "[ERR] first error\n");
    r.files_errored = 1;
    assert_eq!(text(&r, false),
        "[ERR] Indexing failed - all 1 files had errors\nError breakdown\n1 writer_lock\n1 other\n");
    let mut partial = indexed(2); partial.success = false;
    partial.errors = vec![entry(Some("parse_error"), Severity::Warning, "parse warn", Some("a.py"))];
    assert_eq!(text(&partial, false),
        "[OK] Indexed 2 files\n[i] 0 nodes, 0 edges in 0ms\n[!] parse warn\n");
}

#[test]
fn recovery_renderer_indexed_golden_orders_parse_partial_then_salvage_warnings() {
    assert_eq!(text(&mixed(), true), concat!(
        "[OK] Indexed 1,234 files (2 could not be parsed)\n",
        "[i] 2,345 nodes, 3 edges in 1.5s\n",
        "[!] parse warn\n",
        "[!] partial one\n",
        "[!] 2 file(s) indexed from comment-stripped source after repeated parse failures - symbols may be incomplete (src/s1.py, src/s2.py)\n",
        "Error breakdown\n",
        "1 files could not be read\n",
        "1 files failed to parse\n",
        "[i] See .ccting/errors.log for details\n",
        "[i] The index is fully usable - only the failed files are missing.\n"));
}

#[test]
fn recovery_renderer_warning_groups_keep_fixed_order_whatever_the_input_order() {
    let mut r = indexed(1);
    r.errors = vec![entry(Some("salvaged_stripped"), Severity::Warning, "salvaged", Some("src/s1.py")),
        entry(Some("index_partial"), Severity::Warning, "partial", None),
        entry(Some("parse_error"), Severity::Warning, "parse", Some("src/p.py"))];
    assert_eq!(text(&r, false), concat!(
        "[OK] Indexed 1 files\n",
        "[i] 0 nodes, 0 edges in 0ms\n",
        "[!] parse\n",
        "[!] partial\n",
        "[!] 1 file(s) indexed from comment-stripped source after repeated parse failures - symbols may be incomplete (src/s1.py)\n"));
}

#[test]
fn recovery_renderer_salvage_samples_three_files_then_ellipsis() {
    let mut five = indexed(5);
    five.errors = salvaged(&["p1.py", "p2.py", "p3.py", "p4.py", "p5.py"]);
    assert_eq!(text(&five, false), concat!(
        "[OK] Indexed 5 files\n",
        "[i] 0 nodes, 0 edges in 0ms\n",
        "[!] 5 file(s) indexed from comment-stripped source after repeated parse failures - symbols may be incomplete (p1.py, p2.py, p3.py, ...)\n"));
    let mut three = indexed(3);
    three.errors = salvaged(&["p1.py", "p2.py", "p3.py"]);
    assert_eq!(text(&three, false), concat!(
        "[OK] Indexed 3 files\n",
        "[i] 0 nodes, 0 edges in 0ms\n",
        "[!] 3 file(s) indexed from comment-stripped source after repeated parse failures - symbols may be incomplete (p1.py, p2.py, p3.py)\n"));
}

#[test]
fn recovery_renderer_error_breakdown_is_first_seen_and_counts_only_errors() {
    let mut r = indexed(1); r.files_errored = 7;
    r.errors = vec![
        entry(Some("read_error"), Severity::Error, "e1", Some("a.py")),
        entry(Some("path_traversal"), Severity::Error, "e2", Some("b.py")),
        entry(Some("parse_error"), Severity::Warning, "parse warning", Some("c.py")),
        entry(Some("read_error"), Severity::Error, "e4", Some("d.py")),
        entry(None, Severity::Error, "e5", Some("e.py")),
        entry(Some(""), Severity::Error, "e6", Some("f.py")),
        entry(Some("size_exceeded"), Severity::Error, "e7", Some("g.py")),
        entry(Some("custom_code"), Severity::Error, "e8", Some("h.py")),
        entry(Some("unsupported_language"), Severity::Error, "e9", Some("i.py")),
        entry(Some("parser_error"), Severity::Error, "e10", Some("j.py")),
        entry(Some("path_traversal"), Severity::Error, "e11", Some("k.py")),
    ];
    assert_eq!(text(&r, false), concat!(
        "[OK] Indexed 1 files (7 could not be parsed)\n",
        "[i] 0 nodes, 0 edges in 0ms\n",
        "[!] parse warning\n",
        "Error breakdown\n",
        "2 files could not be read\n",
        "2 blocked paths\n",
        "2 unknown\n",
        "1 files exceeded size limit\n",
        "1 custom_code\n",
        "1 unsupported language\n",
        "1 parser initialization failures\n",
        "[i] The index is fully usable - only the failed files are missing.\n"));
}

#[test]
fn recovery_renderer_footers_appear_only_under_their_conditions() {
    let mut salvage_only = indexed(2);
    salvage_only.errors = salvaged(&["src/s.py"]);
    let body = concat!(
        "[OK] Indexed 2 files\n",
        "[i] 0 nodes, 0 edges in 0ms\n",
        "[!] 1 file(s) indexed from comment-stripped source after repeated parse failures - symbols may be incomplete (src/s.py)\n");
    assert_eq!(text(&salvage_only, true), format!("{body}[i] See .ccting/errors.log for details\n"));
    assert_eq!(text(&salvage_only, false), body);

    let mut all_failed = result(); all_failed.files_errored = 1;
    all_failed.errors = vec![entry(Some("read_error"), Severity::Error, "read", Some("src/a.py"))];
    assert_eq!(text(&all_failed, true), concat!(
        "[ERR] Indexing failed - all 1 files had errors\n",
        "Error breakdown\n",
        "1 files could not be read\n",
        "[i] See .ccting/errors.log for details\n"));

    let mut both = indexed(1); both.files_errored = 1;
    both.errors = vec![entry(Some("read_error"), Severity::Error, "read", Some("src/a.py")),
        entry(Some("salvaged_stripped"), Severity::Warning, "salvaged", Some("src/s.py"))];
    let footer = text(&both, true);
    assert_eq!(footer.matches("See .ccting/errors.log").count(), 1, "{footer}");
    assert_eq!(footer, concat!(
        "[OK] Indexed 1 files (1 could not be parsed)\n",
        "[i] 0 nodes, 0 edges in 0ms\n",
        "[!] 1 file(s) indexed from comment-stripped source after repeated parse failures - symbols may be incomplete (src/s.py)\n",
        "Error breakdown\n",
        "1 files could not be read\n",
        "[i] See .ccting/errors.log for details\n",
        "[i] The index is fully usable - only the failed files are missing.\n"));
}

#[test]
fn recovery_renderer_empty_and_unsupported_projects_print_exact_lines() {
    assert_eq!(text(&result(), true), "[!] No files found to index\n");
    let mut unsupported = result(); unsupported.files_unsupported = 20;
    assert_eq!(text(&unsupported, true), concat!(
        "[!] No supported source files found - 20 file(s) present, none in a language Ting indexes\n",
        "[i] Ting is inactive for this workspace — searches will return nothing. Use your own file tools here.\n"));
}

#[test]
fn recovery_renderer_every_write_failure_is_returned_to_the_caller() {
    let mut early = result(); early.success = false;
    early.errors = vec![entry(Some("writer_lock"), Severity::Error, "another writer", None)];
    let mut all_failed = result(); all_failed.files_errored = 1;
    all_failed.errors = vec![entry(Some("read_error"), Severity::Error, "read", Some("src/a.py"))];
    let mut unsupported = result(); unsupported.files_unsupported = 3;
    for r in [early, all_failed, mixed(), unsupported] {
        let mut counted = Refusing { writes: 0, from: usize::MAX };
        print_index_result(&r, true, crate::index_support::LogStyle::Plain, &ASCII_GLYPHS, &mut counted).unwrap();
        let total = counted.writes;
        assert!(total > 0);
        for from in 0..total {
            let mut sink = Refusing { writes: 0, from };
            assert!(print_index_result(&r, true, crate::index_support::LogStyle::Plain, &ASCII_GLYPHS, &mut sink).is_err(),
                "a refused write at {from} of {total} was swallowed");
        }
    }
}
