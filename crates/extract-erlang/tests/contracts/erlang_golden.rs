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

use serde_json::Value;

use crate::erlang_support::extract_erlang;

/// The fixture `fixtures/erlang/<fixture>`, extracted as the module `path`, compared in full with its golden.
fn assert_matches_golden(fixture: &str, path: &str) {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../extract-golden/tests/extract");
    let source = std::fs::read_to_string(root.join("fixtures/erlang").join(fixture)).expect("fixture");
    let result = extract_erlang(path, &source);
    let golden_text = std::fs::read_to_string(root.join("golden/erlang").join(format!("{fixture}.json"))).expect("golden");
    let golden: Value = serde_json::from_str(&golden_text).expect("golden json");
    assert_eq!(extract_golden::ordered(&result), golden, "{fixture}");
}

#[test]
fn arity_and_clause_splits_match_ordered_fork_results() {
    assert_matches_golden("arity_split.erl", "src/inter.erl");
    assert_matches_golden("classify.erl", "src/m.erl");
}
