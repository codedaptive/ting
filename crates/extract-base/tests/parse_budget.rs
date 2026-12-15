//! Zone integration test: the walker, `extract_tree_sitter_with`, with a zero parse budget on upstream's looping TSX
//! input.
use ::shared_model::{ExtractionError, ExtractionResult, Severity};
use extract_base_context::ExtractCancel;
use extract_base::tree_sitter::{extract_tree_sitter_with, read_a_tree};
use extract_probes::Tsx;

#[test]
fn zit_a_parse_past_its_budget_returns_the_timeout_answer() {
    // Upstream's looping input (#3274): the TSX parse never ends, so a zero budget always runs out. The fork's answer
    // (ParseTimeoutError caught before the file node is pushed), with the walk's zero duration.
    let result = extract_tree_sitter_with(
        "src/loop.tsx",
        "<a {{b:>c:d(e f)",
        &Tsx,
        &ExtractCancel::new(),
        1_700_000_000_123,
        true,
        Some(0),
    );
    let expected = ExtractionResult {
        errors: vec![ExtractionError {
            message: "Parse timed out after 0ms".into(),
            file_path: Some("src/loop.tsx".into()),
            line: None,
            column: None,
            severity: Severity::Error,
            code: Some("parse_error".into()),
        }],
        ..ExtractionResult::default()
    };
    let result = result.unwrap();
    assert!(!read_a_tree(&result));
    assert_eq!(result, expected);
}
