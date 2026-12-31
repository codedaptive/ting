// codechi:test rit
use ::shared::{ExtractionError, Language, Severity};
use super::is_fallback_only::is_fallback_only;
use crate::database::test_store::file;

#[test]
fn is_fallback_only_marks_only_fallback_only_rows() {
    let error = |code: &str, severity| ExtractionError {
        message: "extraction".into(), file_path: None, line: None, column: None, severity, code: Some(code.into()),
    };
    let fallback = error("fallback_only", Severity::Warning);
    let fallback_error = error("fallback_only", Severity::Error);
    let parse = error("parse_error", Severity::Warning);
    let no_extractor = error("no_extractor", Severity::Warning);
    let parser = error("parser_error", Severity::Warning);
    let other = error("other", Severity::Warning);
    let cases = [
        ("nodes", 3, Some(vec![fallback.clone()]), true),
        ("no nodes", 0, Some(vec![fallback.clone()]), true),
        ("also parse error", 3, Some(vec![fallback.clone(), parse]), false),
        ("also no extractor", 0, Some(vec![fallback.clone(), no_extractor]), false),
        ("also parser error", 3, Some(vec![fallback.clone(), parser]), false),
        ("error severity, no nodes", 0, Some(vec![fallback_error.clone()]), false),
        ("error severity, nodes", 3, Some(vec![fallback_error]), true),
        ("no errors", 3, None, false),
        ("empty errors", 3, Some(vec![]), false),
        ("other code only", 3, Some(vec![other]), false),
    ];
    let mut failures = Vec::new();
    for (name, nodes, errors, expected) in cases {
        let mut row = file("case.ts", "hash");
        row.node_count = nodes;
        row.language = Language::Typescript;
        row.errors = errors;
        let actual = is_fallback_only(&row);
        if actual != expected { failures.push(format!("{name}: expected {expected}, got {actual}")); }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
