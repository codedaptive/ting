// codechi:test zut
//! `ExtractionError` JSON shape.

use super::{ExtractionError, Severity};

#[test]
fn an_error_reads_with_only_message_and_severity() {
    let error: ExtractionError =
        serde_json::from_str(r#"{"message":"boom","severity":"warning"}"#).unwrap();
    assert_eq!(error.severity, Severity::Warning);
    assert_eq!(error.file_path, None);
    assert_eq!(
        serde_json::to_string(&error).unwrap(),
        r#"{"message":"boom","severity":"warning"}"#
    );
}
