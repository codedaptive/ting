// codechi:test rit
//! The getParser-null result (src/extraction/tree-sitter.ts:982-997 at f2b04c92): one parser_error, nothing extracted.

use super::parser_error_result;
use ::shared::ExtractionError;
use ::shared::Language;
use ::shared::Severity;

fn only_error(language: Language) -> ExtractionError {
    let result = parser_error_result("src/app.erl", language);
    assert_eq!(result.errors.len(), 1);
    result.errors.into_iter().next().expect("one error")
}

#[test]
fn zut_erlang_message_names_the_language() {
    assert_eq!(only_error(Language::Erlang).message, "Failed to get parser for language: erlang");
}

#[test]
fn zut_cpp_message_names_the_language() {
    assert_eq!(only_error(Language::Cpp).message, "Failed to get parser for language: cpp");
}

#[test]
fn zut_typescript_message_names_the_language() {
    assert_eq!(only_error(Language::Typescript).message, "Failed to get parser for language: typescript");
}

#[test]
fn zut_error_carries_path_code_and_severity_without_position() {
    let error = only_error(Language::Erlang);
    assert_eq!(error.file_path.as_deref(), Some("src/app.erl"));
    assert_eq!(error.code.as_deref(), Some("parser_error"));
    assert_eq!(error.severity, Severity::Error);
    assert_eq!(error.line, None);
    assert_eq!(error.column, None);
}

#[test]
fn zut_nothing_is_extracted() {
    let result = parser_error_result("src/app.erl", Language::Erlang);
    assert!(result.nodes.is_empty());
    assert!(result.edges.is_empty());
    assert!(result.unresolved_references.is_empty());
}

#[test]
fn zut_parser_error_duration_ms_is_zero() {
    let result = parser_error_result("src/app.erl", Language::Erlang);
    assert_eq!(result.duration_ms, 0.0);
}
