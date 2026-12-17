// codechi:test rit
use super::result_outcome::result_outcome;
use super::FileOutcome;
use ::shared::ExtractionError;
use ::shared::ExtractionResult;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use ::shared::Severity;

fn node() -> Node {
    Node {
        id: "id".into(),
        kind: NodeKind::Function,
        name: "f".into(),
        qualified_name: "f".into(),
        file_path: "f.erl".into(),
        language: Language::Erlang,
        start_line: 1,
        end_line: 1,
        start_column: 0,
        end_column: 1,
        docstring: None,
        signature: None,
        visibility: None,
        is_exported: None,
        is_async: None,
        is_static: None,
        is_abstract: None,
        decorators: None,
        type_parameters: None,
        return_type: None,
        updated_at: 0,
    }
}

fn error(code: &str, severity: Severity) -> ExtractionError {
    ExtractionError {
        message: "extraction diagnostic".into(),
        file_path: None,
        line: None,
        column: None,
        severity,
        code: Some(code.into()),
    }
}

#[test]
fn parser_error_takes_precedence_over_nodes_even_as_warning() {
    let result = ExtractionResult {
        nodes: vec![node()],
        errors: vec![error("other", Severity::Error), error("parser_error", Severity::Warning)],
        ..ExtractionResult::default()
    };
    assert_eq!(result_outcome(Language::Erlang, &result), FileOutcome::Errored);
}

#[test]
fn nodes_take_precedence_over_error_severity() {
    let result = ExtractionResult {
        nodes: vec![node()],
        errors: vec![error("parse_error", Severity::Error)],
        ..ExtractionResult::default()
    };
    assert_eq!(result_outcome(Language::Erlang, &result), FileOutcome::Indexed);
}

#[test]
fn error_severity_without_nodes_is_errored() {
    let result = ExtractionResult {
        errors: vec![error("parse_error", Severity::Error)],
        ..ExtractionResult::default()
    };
    assert_eq!(result_outcome(Language::Erlang, &result), FileOutcome::Errored);
}

#[test]
fn warning_without_nodes_in_non_file_level_language_is_empty() {
    let result = ExtractionResult {
        errors: vec![error("warning", Severity::Warning)],
        ..ExtractionResult::default()
    };
    assert_eq!(result_outcome(Language::Svelte, &result), FileOutcome::Empty);
}

#[test]
fn file_level_languages_without_nodes_or_errors_are_indexed() {
    for language in [Language::Yaml, Language::Twig, Language::Properties] {
        assert_eq!(result_outcome(language, &ExtractionResult::default()), FileOutcome::Indexed, "{language:?}");
    }
}

#[test]
fn non_file_level_language_without_nodes_or_errors_is_empty() {
    assert_eq!(result_outcome(Language::Svelte, &ExtractionResult::default()), FileOutcome::Empty);
}

#[test]
fn error_severity_takes_precedence_over_file_level_language() {
    let result = ExtractionResult {
        errors: vec![error("parse_error", Severity::Error)],
        ..ExtractionResult::default()
    };
    assert_eq!(result_outcome(Language::Yaml, &result), FileOutcome::Errored);
}
