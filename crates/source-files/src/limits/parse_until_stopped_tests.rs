// codechi:test zut
use super::parse_until_stopped;

fn rust_parser() -> tree_sitter::Parser {
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&tree_sitter_rust::LANGUAGE.into()).unwrap();
    parser
}

#[test]
fn parse_until_stopped_obeys_stop_and_resets() {
    let long_source = "fn f() { let x = 1; }\n".repeat(20_000);
    let cases: [(&str, &str, fn() -> bool, Option<&str>, bool); 3] = [
        ("stop", &long_source, || true, None, false),
        ("continue", "fn main() {}", || false, Some("source_file"), false),
        ("reuse after stop", &long_source, || true, None, true),
    ];
    for (name, source, stop, expected, reuse) in cases {
        let mut parser = rust_parser();
        let tree = parse_until_stopped(&mut parser, source, stop);
        assert_eq!(tree.as_ref().map(|tree| tree.root_node().kind()), expected, "{name}");
        if reuse {
            let tree = parse_until_stopped(&mut parser, "fn g() {}", || false).unwrap();
            let root = tree.root_node();
            assert_eq!((root.kind(), root.end_byte(), root.has_error()), ("source_file", 9, false), "{name}");
        }
    }
}
