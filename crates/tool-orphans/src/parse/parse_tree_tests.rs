// codechi:test rit
use extract_base::rust::RustExtractor;
use extract_base::swift::SwiftExtractor;

use super::parse_tree::parse_tree;

#[test]
fn rit_rust_source_parses_with_the_rust_grammar() {
    let tree = parse_tree(&RustExtractor, "fn a() {}\n").unwrap();
    assert_eq!(tree.root_node().kind(), "source_file");
    assert_eq!(tree.root_node().named_child(0).map(|n| n.kind()), Some("function_item"));
}

#[test]
fn rit_swift_source_parses_with_the_swift_grammar() {
    let tree = parse_tree(&SwiftExtractor, "func a() {}\n").unwrap();
    assert_eq!(tree.root_node().named_child(0).map(|n| n.kind()), Some("function_declaration"));
}
