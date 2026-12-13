use source_files_limits::parse_within_budget;
use source_model::resolve_parse_budget_ms;
use source_model::resolve_parse_timeout_ms;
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
fn scales_with_size_up_to_the_cap() {
    let rows: [((u32, usize), u32); 8] = [
        ((10000, 0), 10000),
        ((10000, 99_999), 10000),
        ((10000, 100_000), 20000),
        ((10000, 1_000_000), 20000),
        ((30000, 500_000), 30000),
        ((0, 16), 0),
        ((5000, 250_000), 20000),
        ((0, 100_000), 10000),
    ];
    for ((base_ms, length), expected) in rows {
        assert_eq!(
            resolve_parse_budget_ms(base_ms, length),
            expected,
            "base {base_ms}, length {length}"
        );
    }
}

#[test]
fn reads_the_override_as_the_fork_does() {
    let rows: [(Option<&str>, u32); 15] = [
        (None, 10000),
        (Some(""), 10000),
        (Some("5000"), 5000),
        (Some(" 2500 "), 2500),
        (Some("1500.9"), 1500),
        (Some("1e4"), 10000),
        (Some("0x10"), 16),
        (Some("0"), 10000),
        (Some("-5"), 10000),
        (Some("abc"), 10000),
        (Some("Infinity"), 10000),
        (Some("0.5"), 0),
        (Some("12ms"), 10000),
        (Some("1_000"), 10000),
        (Some("99999999999"), 4294967295),
    ];
    for (env_val, expected) in rows {
        assert_eq!(resolve_parse_timeout_ms(env_val), expected, "env value {env_val:?}");
    }
}
