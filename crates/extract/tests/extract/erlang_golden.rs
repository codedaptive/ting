// codechi:test rit
//! Full ordered extraction results for the Erlang fixtures in `fixtures/erlang`, each compared with its golden in
//! `golden/erlang/<fixture>.json`. The goldens are derived by hand from the pinned fork (f2b04c92) and the pinned
//! grammar, not from this crate's output: node ids from `generateNodeId` (`src/extraction/tree-sitter-helpers.ts`,
//! the first 32 hex digits of SHA-256 over `filePath:kind:name:line`, prefixed by the kind; the file node is
//! `file:<path>`), the walker's file, namespace and `contains` emission (`src/extraction/tree-sitter.ts`: `extract`,
//! `createNode`, `extractFilePackage`), the Erlang hooks (`src/extraction/languages/erlang.ts`: `handleFunDecl`) and
//! its call branch in `extractCall`, and the node extents of tree-sitter-erlang 0.19.0 (`grammar.js`: a `fun_decl`
//! holds its clause and the `;` or `.` after it). Only `durationMs` and each node's `updatedAt` are left out of a
//! result; every other key the shared types serialise is compared, in emission order.

use std::path::PathBuf;

use serde::Serialize;
use serde_json::{json, Value};
use ::shared::ExtractionResult;

use crate::erlang_support::extract_erlang;

fn dir(sub: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/extract").join(sub)
}

/// Each item as its shared serde form, in order.
fn serialised<T: Serialize>(items: &[T]) -> Vec<Value> {
    items.iter().map(|item| serde_json::to_value(item).expect("serialise")).collect()
}

/// The result as its golden holds it: nodes without `updatedAt`, then edges, references and errors, each in the order
/// the walker emitted them.
fn full_result(result: &ExtractionResult) -> Value {
    let nodes: Vec<Value> = result
        .nodes
        .iter()
        .map(|node| {
            let mut value = serde_json::to_value(node).expect("serialise");
            if let Value::Object(map) = &mut value {
                map.remove("updatedAt");
            }
            value
        })
        .collect();
    json!({
        "nodes": nodes,
        "edges": serialised(&result.edges),
        "unresolvedReferences": serialised(&result.unresolved_references),
        "errors": serialised(&result.errors),
    })
}

/// The fixture `fixtures/erlang/<fixture>`, extracted as the module `path`, compared in full with its golden.
fn assert_matches_golden(fixture: &str, path: &str) {
    let source = std::fs::read_to_string(dir("fixtures/erlang").join(fixture)).expect("fixture");
    let result = extract_erlang(path, &source);
    let golden_text = std::fs::read_to_string(dir("golden/erlang").join(format!("{fixture}.json"))).expect("golden");
    let golden: Value = serde_json::from_str(&golden_text).expect("golden json");
    assert_eq!(full_result(&result), golden, "{fixture}");
}

#[test]
fn arity_split_full_result_matches_its_golden_in_emission_order() {
    assert_matches_golden("arity_split.erl", "src/inter.erl");
}

#[test]
fn a_multi_clause_module_full_result_matches_its_golden_in_emission_order() {
    assert_matches_golden("classify.erl", "src/m.erl");
}
