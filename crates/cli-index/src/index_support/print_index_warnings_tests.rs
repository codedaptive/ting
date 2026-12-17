// codechi:test rit
use super::print_index_warnings;
use ::cli_support::ASCII_GLYPHS;
use ::shared::ExtractionError;
use ::shared::Severity;

fn error(code: &str, severity: Severity, message: &str, file: Option<&str>) -> ExtractionError {
    ExtractionError { code: Some(code.into()), severity, message: message.into(),
        file_path: file.map(Into::into), line: None, column: None }
}

#[test]
fn clack_warnings_are_framed_at_warn_level() {
    let errors = [error("parse_error", Severity::Warning, "parse warning", None),
        error("index_partial", Severity::Warning, "partial", None)];
    let mut out = Vec::new();
    print_index_warnings(&errors, crate::index_support::LogStyle::Clack, &::cli_support::UNICODE_GLYPHS, &mut out).unwrap();
    assert_eq!(out, "│\n▲  parse warning\n│\n▲  partial\n".as_bytes());
}

#[test]
fn only_parse_warnings_are_severity_filtered_and_groups_keep_their_order() {
    let errors = [
        error("salvaged_stripped", Severity::Error, "salvaged", Some("s.py")),
        error("index_partial", Severity::Error, "partial", None),
        error("parse_error", Severity::Error, "not a warning", None),
        error("parse_error", Severity::Warning, "parse warning", None),
    ];
    let mut out = Vec::new();
    print_index_warnings(&errors, crate::index_support::LogStyle::Plain, &ASCII_GLYPHS, &mut out).unwrap();
    assert_eq!(String::from_utf8(out).unwrap(), concat!(
        "[!] parse warning\n[!] partial\n",
        "[!] 1 file(s) indexed from comment-stripped source after repeated parse failures - symbols may be incomplete (s.py)\n"));
}

#[test]
fn salvage_samples_only_the_first_three_entries_even_when_one_has_no_path() {
    let errors = [None, Some("one.py"), Some("two.py"), Some("four.py")].map(|file|
        error("salvaged_stripped", Severity::Warning, "salvaged", file));
    let mut out = Vec::new();
    print_index_warnings(&errors, crate::index_support::LogStyle::Plain, &ASCII_GLYPHS, &mut out).unwrap();
    assert_eq!(String::from_utf8(out).unwrap(),
        "[!] 4 file(s) indexed from comment-stripped source after repeated parse failures - symbols may be incomplete (one.py, two.py, ...)\n");
}
