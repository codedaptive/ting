// codechi:test rit
use ::shared::{ExtractionError, Language, Severity};
use super::is_size_exceeded::is_size_exceeded;
use crate::database::test_store::file;

#[test]
fn is_size_exceeded_marks_only_size_exceeded_rows() {
    let error = |code: &str, severity| ExtractionError {
        message: "extraction".into(), file_path: None, line: None, column: None, severity, code: Some(code.into()),
    };
    let size = error("size_exceeded", Severity::Warning);
    let cases = [
        ("oversize", "case.ts", 0, Language::Typescript, Some(vec![size.clone()]), true),
        ("nodes", "case.ts", 1, Language::Typescript, Some(vec![size.clone()]), false),
        ("parse error", "case.ts", 0, Language::Typescript, Some(vec![size.clone(), error("parse_error", Severity::Warning)]), false),
        ("no extractor", "case.ts", 0, Language::Typescript, Some(vec![size.clone(), error("no_extractor", Severity::Warning)]), false),
        ("fallback only", "case.ts", 0, Language::Typescript, Some(vec![size.clone(), error("fallback_only", Severity::Warning)]), false),
        ("error severity", "case.ts", 0, Language::Typescript, Some(vec![size.clone(), error("other", Severity::Error)]), false),
        ("no errors", "case.ts", 0, Language::Typescript, None, false),
        ("empty errors", "case.ts", 0, Language::Typescript, Some(vec![]), false),
        ("file-level language", "case.yaml", 0, Language::Yaml, Some(vec![size.clone()]), true),
        ("extensionless", "conf/routes", 0, Language::Typescript, Some(vec![size]), true),
    ];
    let mut failures = Vec::new();
    for (name, path, nodes, language, errors, expected) in cases {
        let mut row = file(path, "hash");
        row.node_count = nodes;
        row.language = language;
        row.errors = errors;
        let actual = is_size_exceeded(&row);
        if actual != expected { failures.push(format!("{name}: expected {expected}, got {actual}")); }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
