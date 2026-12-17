// codechi:test rit
use ::shared::{ExtractionError, Language, Severity};
use super::is_no_extractor::is_no_extractor;
use crate::database::test_store::file;

#[test]
fn is_no_extractor_marks_only_no_extractor_rows() {
    let error = |code: &str, severity| ExtractionError {
        message: "extraction".into(), file_path: None, line: None, column: None, severity, code: Some(code.into()),
    };
    let no = error("no_extractor", Severity::Warning);
    let parse = error("parse_error", Severity::Warning);
    let other = error("other", Severity::Error);
    let cases = [
        ("no extractor", 0, Language::Typescript, Some(vec![no.clone()]), true),
        ("nodes", 1, Language::Typescript, Some(vec![no.clone()]), false),
        ("also parse error", 0, Language::Typescript, Some(vec![no.clone(), parse.clone()]), false),
        ("parse error", 0, Language::Typescript, Some(vec![parse]), false),
        ("no errors", 0, Language::Typescript, None, false),
        ("empty errors", 0, Language::Typescript, Some(vec![]), false),
        ("also error severity", 0, Language::Typescript, Some(vec![no.clone(), other]), false),
        ("file-level language", 0, Language::Yaml, Some(vec![no]), true),
    ];
    let mut failures = Vec::new();
    for (name, nodes, language, errors, expected) in cases {
        let mut row = file("case.ts", "hash");
        row.node_count = nodes;
        row.language = language;
        row.errors = errors;
        let actual = is_no_extractor(&row);
        if actual != expected { failures.push(format!("{name}: expected {expected}, got {actual}")); }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
