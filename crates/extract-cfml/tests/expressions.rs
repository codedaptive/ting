//! Synthesized-source references go back to their expression's scope and the file's columns.

use ::extract_base::markup::bare_ref;
use ::shared_model::{EdgeKind, ExtractionError, ExtractionResult, Language, Severity};
use extract_cfml::blocks::{BlockTarget, TagExpression};

fn expr(row: u32, column: u32, text_column: u32, scope: &str) -> TagExpression {
    TagExpression { start_byte: 0, end_byte: 1, row, column, text_column, scope_id: scope.into() }
}

fn error(severity: Severity) -> ExtractionError {
    ExtractionError { message: "m".into(), file_path: None, line: None, column: None, severity, code: None }
}

#[test]
fn references_are_owned_by_their_expression_and_moved_to_file_columns() {
    let mut result_file = shared_model::ExtractionResult::default();
    let mut extractor = BlockTarget { file_path: "m/S.cfc", language: Language::Cfscript, result: &mut result_file };
    // Row 2: `b(1)` at file column 7 copied to column 0, `c(2)` at file column 21 copied to column 5.
    let expressions = vec![expr(2, 7, 0, "fa"), expr(2, 21, 5, "fb"), expr(4, 10, 0, "fc")];
    let result = ExtractionResult {
        unresolved_references: vec![
            bare_ref("file:m/S.cfc", "b".into(), EdgeKind::Calls, 3, 0),
            bare_ref("file:m/S.cfc", "c".into(), EdgeKind::Calls, 3, 5),
            bare_ref("file:m/S.cfc", "e".into(), EdgeKind::Calls, 6, 4),
        ],
        errors: vec![error(Severity::Warning), error(Severity::Error)],
        ..ExtractionResult::default()
    };
    extractor.adopt_tag_expression_refs(&expressions, result);
    let got: Vec<(&str, &str, u32, u32)> = extractor
        .result
        .unresolved_references
        .iter()
        .map(|r| (r.reference_name.as_str(), r.from_node_id.as_str(), r.line, r.column))
        .collect();
    assert_eq!(got, [("b", "fa", 3, 7), ("c", "fb", 3, 21), ("e", "fc", 6, 4)]);
    assert!(extractor.result.unresolved_references.iter().all(|r| r.file_path.as_deref() == Some("m/S.cfc")));
    assert!(extractor.result.unresolved_references.iter().all(|r| r.language == Some(Language::Cfscript)));
    assert_eq!(extractor.result.errors.len(), 1);
    assert_eq!(extractor.result.errors[0].severity, Severity::Error);
}
