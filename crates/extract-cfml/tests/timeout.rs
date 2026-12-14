//! This test runs in its own binary so the zero budget cannot affect another extraction.

use extract_cfml::cfml::extract_cfml;
use shared_model::{ExtractionError, Language, Severity};

#[test]
fn an_expired_budget_returns_a_parse_error_without_nodes() {
    // A positive fractional timeout rounds down to zero. The source stays below the budget scaling threshold.
    std::env::set_var("CCTING_PARSE_TIMEOUT_MS", "0.5");
    let source = "<cfset a = 1>\n".repeat(5_000);
    let result = extract_cfml("m/a.cfm", &source, Language::Cfml);
    assert!(result.nodes.is_empty());
    assert_eq!(
        result.errors,
        [ExtractionError {
            message: "Parse timed out after 0ms".to_string(),
            file_path: None,
            line: None,
            column: None,
            severity: Severity::Error,
            code: Some("parse_error".to_string()),
        }]
    );
}
