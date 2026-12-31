// codechi:test rit
use super::unrecorded_bundle::unrecorded_bundle;
use super::FileOutcome;
use ::shared::{ExtractionError, Severity};

#[test]
fn keeps_errors_without_record_or_rows() {
    let error = ExtractionError {
        message: "oops".into(),
        file_path: None,
        line: None,
        column: None,
        severity: Severity::Error,
        code: None,
    };
    let bundle = unrecorded_bundle("a.rs", FileOutcome::ReadError, vec![error.clone()]);
    assert_eq!(bundle.path, "a.rs");
    assert_eq!(bundle.outcome, FileOutcome::ReadError);
    assert!(bundle.record.is_none());
    assert!(bundle.nodes.is_empty() && bundle.edges.is_empty() && bundle.references.is_empty());
    assert_eq!(bundle.errors, vec![error]);
}
