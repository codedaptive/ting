// codechi:test rit
//! The fork's parse-error rule (`src/extraction/tree-sitter.ts`, lines 1068-1094): a warning `parse_error` when the tree
//! has errors and no symbol survived; the file is still indexed. The input is chosen so that no symbol can survive.

use ::shared::Severity;

use crate::erlang_support::extract_erlang;

#[test]
fn a_module_whose_tree_has_errors_and_no_symbols_gets_a_parse_error_warning() {
    let result = extract_erlang("src/broken.erl", "f((;\n");
    let warning = result.errors.iter().find(|e| e.code.as_deref() == Some("parse_error"));
    assert!(warning.is_some_and(|e| e.severity == Severity::Warning), "{:?}", result.errors);
}
