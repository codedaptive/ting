use extract_base::{parse_timeout_ms, parse_within_budget};
use std::time::Duration;

fn rust_parser() -> tree_sitter::Parser {
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&tree_sitter_rust::LANGUAGE.into()).unwrap();
    parser
}

#[test]
fn leaves_the_parser_usable_after_giving_up() {
    let mut parser = rust_parser();
    let source = "fn f() { let x = 1; }\n".repeat(20_000);
    assert!(parse_within_budget(&mut parser, &source, Duration::ZERO).is_none());
    assert!(parse_within_budget(&mut parser, "fn g() {}", Duration::from_secs(3)).is_some());
}

#[test]
fn environment_selects_the_timeout() {
    let raw = std::env::var("CCTING_PARSE_TIMEOUT_MS").ok();
    assert_eq!(
        parse_timeout_ms(),
        source_model::resolve_parse_timeout_ms(raw.as_deref())
    );
}
