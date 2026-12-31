// codechi:test rit
use super::never_parsed::never_parsed;
use ::shared::{ExtractionError, FileRecord, Language, Severity};

#[test]
fn cancelled_kernel_is_never_parsed() {
    let record = FileRecord {
        path: "a.rs".into(),
        content_hash: "hash".into(),
        language: Language::Rust,
        size: 1,
        modified_at: 1,
        indexed_at: 1,
        node_count: 0,
        errors: Some(vec![ExtractionError {
            message: "extraction cancelled".into(),
            file_path: None,
            line: None,
            column: None,
            severity: Severity::Error,
            code: Some("kernel_cancelled".into()),
        }]),
        test_level: None,
        generated: None,
        reads_env: None,
    };
    assert!(never_parsed(&record));
}

#[test]
fn parser_error_marks_a_record_never_parsed() {
    let mut record = FileRecord {
        path: "a.rs".into(),
        content_hash: "hash".into(),
        language: Language::Rust,
        size: 1,
        modified_at: 1,
        indexed_at: 1,
        node_count: 0,
        errors: None,
        test_level: None,
        generated: None,
        reads_env: None,
    };
    assert!(!never_parsed(&record));
    record.errors = Some(Vec::new());
    assert!(!never_parsed(&record));
    let other = ExtractionError {
        message: "parse failed".into(),
        file_path: None,
        line: None,
        column: None,
        severity: Severity::Error,
        code: Some("parse_error".into()),
    };
    record.errors = Some(vec![other.clone()]);
    assert!(!never_parsed(&record));
    record.errors = Some(vec![ExtractionError { code: None, ..other.clone() }]);
    assert!(!never_parsed(&record));
    record.errors = Some(vec![other.clone(), ExtractionError { code: Some("parser_error".into()), ..other }]);
    assert!(never_parsed(&record));
}
