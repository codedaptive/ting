//! A block's "no symbols" warning names the block; other errors pass through with moved lines.

use ::shared_model::{ExtractionError, Language, Severity};
use extract_cfml::blocks::BlockTarget;

fn error(severity: Severity, code: Option<&str>, line: Option<u32>) -> ExtractionError {
    ExtractionError { message: "m".into(), file_path: None, line, column: None, severity, code: code.map(Into::into) }
}

#[test]
fn add_block_errors_rewrites_the_parse_warning_and_moves_other_lines() {
    let mut result_file = shared_model::ExtractionResult::default();
    let mut extractor = BlockTarget { file_path: "dao.cfc", language: Language::Cfml, result: &mut result_file };
    let errors = vec![
        error(Severity::Warning, Some("parse_error"), None),
        error(Severity::Error, Some("parse_error"), Some(2)),
        error(Severity::Warning, Some("other"), None),
    ];
    extractor.add_block_errors(errors, 3, "cfquery", 3);
    let errors = &extractor.result.errors;
    assert_eq!(errors.len(), 3);
    assert_eq!(
        errors[0].message,
        "dao.cfc: <cfquery> at line 3 has a syntax error — the rest of the file is indexed, but calls inside that block may be missing from the graph"
    );
    assert_eq!(
        (errors[0].line, errors[0].severity, errors[0].code.as_deref()),
        (Some(3), Severity::Warning, Some("partial_parse"))
    );
    assert_eq!((errors[1].line, errors[1].code.as_deref()), (Some(5), Some("parse_error")));
    assert_eq!((errors[2].line, errors[2].code.as_deref()), (None, Some("other")));
}
