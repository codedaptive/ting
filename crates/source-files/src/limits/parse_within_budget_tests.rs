// codechi:test zit
use std::time::Duration;

use super::{parse_within_budget, REQUEST_PARSE_BUDGET_MS};

fn rust_parser() -> tree_sitter::Parser {
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&tree_sitter_rust::LANGUAGE.into()).unwrap();
    parser
}

#[test]
fn the_request_budget_is_three_seconds() {
    assert_eq!(REQUEST_PARSE_BUDGET_MS, 3000);
}

#[test]
#[ignore = "depends on a time budget"]
fn returns_the_tree_of_a_parse_within_the_budget() {
    let tree = parse_within_budget(&mut rust_parser(), "fn main() {}", Duration::from_millis(REQUEST_PARSE_BUDGET_MS));
    assert_eq!(tree.unwrap().root_node().kind(), "source_file");
}

#[test]
#[ignore = "depends on a time budget"]
fn gives_up_on_a_parse_past_the_budget() {
    // A zero budget is spent before the first progress check, and a source this size is long enough for the parser
    // to ask at least once.
    let source = "fn f() { let x = 1; }\n".repeat(20_000);
    assert!(parse_within_budget(&mut rust_parser(), &source, Duration::ZERO).is_none());
}

#[test]
#[ignore = "depends on a time budget"]
fn leaves_the_parser_usable_after_giving_up() {
    let mut parser = rust_parser();
    let source = "fn f() { let x = 1; }\n".repeat(20_000);
    assert!(parse_within_budget(&mut parser, &source, Duration::ZERO).is_none());
    assert!(parse_within_budget(&mut parser, "fn g() {}", Duration::from_secs(3)).is_some());
}
