use extract_base::{parser_error_result, KernelError};
use shared_model::{ExtractionError, ExtractionResult, Language, Severity};

#[test]
fn unavailable_grammar_returns_only_a_located_parser_error() {
    for lang in [Language::Erlang, Language::Cpp, Language::Typescript] {
        assert_eq!(
            parser_error_result("src/a", lang),
            ExtractionResult {
                errors: vec![ExtractionError {
                    message: format!("Failed to get parser for language: {}", lang.as_str()),
                    file_path: Some("src/a".into()),
                    line: None,
                    column: None,
                    severity: Severity::Error,
                    code: Some("parser_error".into()),
                }],
                ..Default::default()
            }
        );
    }
}
#[test]
fn display_says_which_failure_it_is() {
    assert_eq!(KernelError::Cancelled.to_string(), "extraction cancelled");
    let defer = KernelError::Defer("defer: parse tree contains errors".into());
    assert_eq!(defer.to_string(), "defer: parse tree contains errors");
    assert_eq!(
        KernelError::Unsupported(Language::Vue).to_string(),
        "the kernel does not extract vue"
    );
    assert_eq!(
        KernelError::NotMarkup(Language::Typescript).to_string(),
        "no markup extractor for typescript"
    );
    assert_eq!(
        KernelError::Failed("no csharp grammar".into()).to_string(),
        "kernel extraction failed: no csharp grammar"
    );
    assert_eq!(
        KernelError::Decode("bad row".into()).to_string(),
        "kernel tables did not decode: bad row"
    );
}
