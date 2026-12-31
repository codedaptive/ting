// codechi:test rit
//! The generic walker's own contract, through the test-only Rust adapter (`rust_test_extractor.rs`): the file node and
//! containment, calls from a nested body, distinct ids, UTF-16 columns, nested functions, and the parse-error warning.
//! Pinned behaviour: `src/extraction/tree-sitter.ts` at f2b04c92 (the createNode containment and file node, the visitNode
//! dispatch, the parse-error warning at lines 1068-1094) and `src/extraction/tree-sitter-helpers.ts` line 43 (columns are
//! zero-based UTF-16 code units).

use super::extract_tree_sitter;
use super::rust_test_extractor::RustTestExtractor;
use ::shared::EdgeKind;
use ::shared::ExtractionResult;
use ::shared::Node;
use ::shared::NodeKind;
use ::shared::ReferenceKind;
use ::shared::Severity;

fn run(source: &str) -> ExtractionResult {
    extract_tree_sitter("src/sample.rs", source, &RustTestExtractor)
}

fn function<'a>(result: &'a ExtractionResult, name: &str) -> &'a Node {
    result
        .nodes
        .iter()
        .find(|n| n.kind == NodeKind::Function && n.name == name)
        .unwrap_or_else(|| panic!("no function {name}"))
}

#[test]
fn the_file_node_comes_first_and_contains_each_top_level_function() {
    let result = run("fn alpha() {\n    beta();\n}\n\nfn beta() {}\n");
    assert_eq!(result.nodes[0].kind, NodeKind::File);
    let file_id = result.nodes[0].id.as_str();
    let alpha = function(&result, "alpha");
    let beta = function(&result, "beta");
    assert_eq!((alpha.start_line, alpha.end_line), (1, 3));
    assert_eq!((beta.start_line, beta.end_line), (5, 5));
    for function in [alpha, beta] {
        let contained = result.edges.iter().any(|e| {
            e.kind == EdgeKind::Contains && e.source == file_id && e.target == function.id
        });
        assert!(contained, "{} is not contained by the file", function.name);
    }
}

#[test]
fn a_call_inside_a_nested_block_is_a_reference_from_the_enclosing_function() {
    let result = run("fn alpha() {\n    if true {\n        beta();\n    }\n}\n\nfn beta() {}\n");
    let alpha = function(&result, "alpha");
    let calls: Vec<&str> = result
        .unresolved_references
        .iter()
        .filter(|r| {
            r.from_node_id == alpha.id && r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls)
        })
        .map(|r| r.reference_name.as_str())
        .collect();
    assert!(calls.contains(&"beta"), "{calls:?}");
}

#[test]
fn same_name_functions_on_different_lines_get_different_ids() {
    let result = run("fn f() {}\nfn f() {}\n");
    let ids: Vec<&str> = result
        .nodes
        .iter()
        .filter(|n| n.kind == NodeKind::Function)
        .map(|n| n.id.as_str())
        .collect();
    assert_eq!(ids.len(), 2);
    assert_ne!(ids[0], ids[1]);
}

#[test]
fn columns_count_utf16_code_units_not_bytes() {
    // The emoji is four bytes and two UTF-16 code units: `fn` starts at column 22 (its byte column would be 24).
    let result = run("const S: &str = \"\u{1F600}\"; fn bb() {}\n");
    assert_eq!(function(&result, "bb").start_column, 22);
}

#[test]
fn a_function_nested_in_a_body_is_contained_by_its_function() {
    let result = run("fn outer() {\n    fn inner() {}\n}\n");
    let outer = function(&result, "outer");
    let inner = function(&result, "inner");
    assert!(result
        .edges
        .iter()
        .any(|e| e.kind == EdgeKind::Contains && e.source == outer.id && e.target == inner.id));
}

#[test]
fn a_tree_with_errors_and_no_symbols_warns_and_keeps_the_file_node() {
    let result = run("fn (((;\n");
    assert_eq!(result.nodes[0].kind, NodeKind::File);
    let warning = result
        .errors
        .iter()
        .find(|e| e.code.as_deref() == Some("parse_error"));
    let warning = warning.expect("a parse_error warning");
    assert_eq!(warning.severity, Severity::Warning);
    assert!(
        warning.message.contains("parse produced no symbols"),
        "{}",
        warning.message
    );
}

#[test]
fn a_tree_with_errors_that_still_has_a_symbol_raises_no_warning() {
    let result = run("fn ok() {}\nfn (((;\n");
    assert!(result.errors.is_empty(), "{:?}", result.errors);
}
