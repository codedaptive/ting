// codechi:test zut
use std::time::Duration;

use super::parse_timeout_entry;
use ::shared::Severity;

#[test]
fn timeout_is_a_parse_error_with_file_and_no_position() {
    let error = parse_timeout_entry("src/a.rs", Duration::from_secs(30));
    assert_eq!(error.message, "Parse timed out after 30000ms");
    assert_eq!(error.code.as_deref(), Some("parse_error"));
    assert_eq!(error.severity, Severity::Error);
    assert_eq!(error.file_path.as_deref(), Some("src/a.rs"));
    assert_eq!((error.line, error.column), (None, None));
}
