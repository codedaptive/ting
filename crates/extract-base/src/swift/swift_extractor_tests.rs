// codechi:test zit
//! Swift walker goldens: the fork's wasm walker, without the native kernel, at e338c283 (tree-sitter-swift 0.7.4).
//! Recipe: crates/extract/tests/extract/defer_recipe/README.md.
use crate::tree_sitter::extract_tree_sitter;
use super::SwiftExtractor;
use serde_json::{json, Value};

fn check(name: &str) {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../extract/tests/extract");
    let source = std::fs::read_to_string(root.join("fixtures/defer_fallback").join(name)).unwrap();
    let expected: Value = serde_json::from_str(&std::fs::read_to_string(root.join("golden/defer_fallback").join(format!("{name}.json"))).unwrap()).unwrap();
    let result = extract_tree_sitter(name, &source, &SwiftExtractor::default());
    let nodes: Vec<Value> = result.nodes.iter().map(|node| {
        let mut value = serde_json::to_value(node).unwrap();
        value.as_object_mut().unwrap().remove("updatedAt");
        value
    }).collect();
    let actual = json!({"nodes": nodes, "edges": result.edges, "unresolvedReferences": result.unresolved_references, "errors": result.errors});
    assert_eq!(actual, expected, "{name}");
}

#[test]
#[ignore = "reads fixtures from disk"]
fn defer_fallback_swift_walker_torture_matches_fork() { check("torture.swift"); }
#[test]
#[ignore = "reads fixtures from disk"]
fn defer_fallback_swift_walker_try_matches_fork() { check("TortureTry.swift"); }
#[test]
#[ignore = "reads fixtures from disk"]
fn defer_fallback_swift_walker_wrapped_calls_match_fork() { check("TortureWrappedCalls.swift"); }
