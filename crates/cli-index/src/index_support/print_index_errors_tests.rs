// codechi:test rit
use super::print_index_errors;
use ::cli_support::ASCII_GLYPHS;
use ::shared::ExtractionError;
use ::shared::Severity;
use ::index::IndexResult;
use ::index::IndexTimings;
use ::index::ResolutionOutcome;

fn result() -> IndexResult {
    IndexResult { success: true, cancelled: false, files_discovered: 0, files_skipped_unsupported: None, top_unsupported_extensions: None, files_indexed: 0,
        files_unsupported: 0, files_skipped: 0, files_errored: 0, nodes_created: 0,
        edges_created: 0, references_stored: 0, errors: vec![],
        resolution: ResolutionOutcome::NotRun { reason: String::new() },
        timings: IndexTimings::default(), warnings: vec![] }
}

#[test]
fn clack_error_breakdown_uses_a_note_and_info_footers() {
    let mut r = result(); r.files_indexed = 1; r.files_errored = 15;
    for (code, count) in [("parse_error", 3), ("read_error", 12)] {
        for _ in 0..count {
            r.errors.push(ExtractionError { code: Some(code.into()), severity: Severity::Error,
                message: "failed".into(), file_path: None, line: None, column: None });
        }
    }
    let mut out = Vec::new();
    print_index_errors(&r, true, crate::index_support::LogStyle::Clack, &::cli_support::UNICODE_GLYPHS, &mut out).unwrap();
    assert_eq!(String::from_utf8(out).unwrap(), concat!(
        "│\n◇  Error breakdown ────────────╮\n",
        "│                              │\n",
        "│  3 files failed to parse     │\n",
        "│  12 files could not be read  │\n",
        "│                              │\n",
        "├──────────────────────────────╯\n",
        "│\n●  See .ccting/errors.log for details\n",
        "│\n●  The index is fully usable — only the failed files are missing.\n",
    ));
}

#[test]
fn kernel_cancelled_error_uses_human_readable_label() {
    let mut r = result(); r.files_errored = 1;
    r.errors.push(ExtractionError { code: Some("kernel_cancelled".into()), severity: Severity::Error,
        message: "cancelled".into(), file_path: None, line: None, column: None });
    let mut out = Vec::new();
    print_index_errors(&r, false, crate::index_support::LogStyle::Plain, &ASCII_GLYPHS, &mut out).unwrap();
    assert_eq!(String::from_utf8(out).unwrap(), "Error breakdown\n1 files cancelled mid-extraction\n");
}

#[test]
fn file_error_count_controls_the_breakdown_even_without_error_entries() {
    let mut r = result(); r.files_errored = 1;
    let mut out = Vec::new();
    print_index_errors(&r, true, crate::index_support::LogStyle::Plain, &ASCII_GLYPHS, &mut out).unwrap();
    assert_eq!(String::from_utf8(out).unwrap(), "Error breakdown\n[i] See .ccting/errors.log for details\n");
}

#[test]
fn salvage_detail_hint_is_independent_of_indexed_count_but_requires_a_project() {
    let mut r = result();
    r.errors.push(ExtractionError { code: Some("salvaged_stripped".into()), severity: Severity::Warning,
        message: "salvaged".into(), file_path: None, line: None, column: None });
    for (project, expected) in [(false, ""), (true, "[i] See .ccting/errors.log for details\n")] {
        let mut out = Vec::new();
        print_index_errors(&r, project, crate::index_support::LogStyle::Plain, &ASCII_GLYPHS, &mut out).unwrap();
        assert_eq!(String::from_utf8(out).unwrap(), expected);
    }
}
