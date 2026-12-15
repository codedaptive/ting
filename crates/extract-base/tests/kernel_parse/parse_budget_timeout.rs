use extract_base::kernel_parse::extract_file_within;
use ::shared_model::{ExtractionError, ExtractionResult, Language, Severity};

#[test]
fn parse_budget_timeout_returns_fork_timeout_result() {
    // Tree-sitter error recovery never finishes this half-typed TSX input without a budget.
    let actual = extract_file_within("src/half_typed.tsx", "<a {{b:>c:d(e f)", Language::Tsx, 0)
        .expect("a parse timeout is an extraction result");

    assert_eq!(
        actual,
        ExtractionResult {
            nodes: vec![],
            edges: vec![],
            unresolved_references: vec![],
            errors: vec![ExtractionError {
                message: "Parse timed out after 0ms".into(),
                file_path: Some("src/half_typed.tsx".into()),
                line: None,
                column: None,
                severity: Severity::Error,
                code: Some("parse_error".into()),
            }],
            duration_ms: 0.0,
            ..Default::default()
        }
    );
}
