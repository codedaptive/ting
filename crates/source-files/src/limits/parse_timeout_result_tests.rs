// codechi:test rit
use super::parse_timeout_result;
use ::shared::{ExtractionError, ExtractionResult, Severity};

#[test]
fn is_the_forks_timeout_result() {
    let expected = ExtractionResult {
        nodes: vec![],
        edges: vec![],
        unresolved_references: vec![],
        errors: vec![ExtractionError {
            message: "Parse timed out after 10000ms".to_string(),
            file_path: Some("src/a.tsx".to_string()),
            line: None,
            column: None,
            severity: Severity::Error,
            code: Some("parse_error".to_string()),
        }],
        duration_ms: 10000.0,
        ..Default::default()
    };
    assert_eq!(parse_timeout_result("src/a.tsx", 10000), expected);
}
