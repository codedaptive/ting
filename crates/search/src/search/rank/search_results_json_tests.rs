// codechi:test rit
//! Fork f2b04c92: `codegraph.ts:1413`, `queries.ts:197-221, 1870, 1888-1902`.
//! Expected JSON comes from Node's `JSON.stringify(value, null, 2)`.

use super::{search_results_json, SearchResult};
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use ::shared::Visibility;

fn minimal_node() -> Node {
    Node {
        id: "id".into(),
        kind: NodeKind::Function,
        name: "name".into(),
        qualified_name: "pkg::name".into(),
        file_path: "src/a.rs".into(),
        language: Language::Rust,
        start_line: 1,
        end_line: 2,
        start_column: 0,
        end_column: 4,
        docstring: None,
        signature: None,
        visibility: None,
        is_exported: None,
        is_async: None,
        is_static: None,
        is_abstract: None,
        decorators: None,
        type_parameters: None,
        return_type: None,
        updated_at: 7,
    }
}

const MINIMAL: &str = r#"[
  {
    "node": {
      "id": "id",
      "kind": "function",
      "name": "name",
      "qualifiedName": "pkg::name",
      "filePath": "src/a.rs",
      "language": "rust",
      "startLine": 1,
      "endLine": 2,
      "startColumn": 0,
      "endColumn": 4,
      "visibility": null,
      "isExported": false,
      "isAsync": false,
      "isStatic": false,
      "isAbstract": false,
      "updatedAt": 7
    },
    "score": 1
  }
]"#;

#[test]
fn empty_results_are_an_empty_array_without_a_newline() {
    assert_eq!(search_results_json(&[]), "[]");
}

#[test]
fn full_node_has_fork_key_order_and_pretty_arrays() {
    let mut node = minimal_node();
    node.docstring = Some("docs".into());
    node.signature = Some("fn name<T>() -> T".into());
    node.visibility = Some(Visibility::Public);
    node.is_exported = Some(true);
    node.is_async = Some(true);
    node.is_static = Some(true);
    node.is_abstract = Some(true);
    node.decorators = Some(vec!["first".into(), "second".into()]);
    node.type_parameters = Some(vec![]);
    node.return_type = Some("T".into());
    assert_eq!(search_results_json(&[SearchResult { node, score: 1.0 }]), r#"[
  {
    "node": {
      "id": "id",
      "kind": "function",
      "name": "name",
      "qualifiedName": "pkg::name",
      "filePath": "src/a.rs",
      "language": "rust",
      "startLine": 1,
      "endLine": 2,
      "startColumn": 0,
      "endColumn": 4,
      "docstring": "docs",
      "signature": "fn name<T>() -> T",
      "visibility": "public",
      "isExported": true,
      "isAsync": true,
      "isStatic": true,
      "isAbstract": true,
      "decorators": [
        "first",
        "second"
      ],
      "typeParameters": [],
      "returnType": "T",
      "updatedAt": 7
    },
    "score": 1
  }
]"#);
}

#[test]
fn minimal_node_omits_optionals_but_keeps_null_visibility_and_false_flags() {
    assert_eq!(search_results_json(&[SearchResult { node: minimal_node(), score: 1.0 }]), MINIMAL);
}

#[test]
fn explicit_false_flags_and_empty_optional_arrays_are_preserved() {
    let mut node = minimal_node();
    node.is_exported = Some(false);
    node.is_async = Some(false);
    node.is_static = Some(false);
    node.is_abstract = Some(false);
    node.decorators = Some(vec![]);
    node.type_parameters = Some(vec![]);
    assert_eq!(search_results_json(&[SearchResult { node, score: 1.0 }]), r#"[
  {
    "node": {
      "id": "id",
      "kind": "function",
      "name": "name",
      "qualifiedName": "pkg::name",
      "filePath": "src/a.rs",
      "language": "rust",
      "startLine": 1,
      "endLine": 2,
      "startColumn": 0,
      "endColumn": 4,
      "visibility": null,
      "isExported": false,
      "isAsync": false,
      "isStatic": false,
      "isAbstract": false,
      "decorators": [],
      "typeParameters": [],
      "updatedAt": 7
    },
    "score": 1
  }
]"#);
}

#[test]
fn two_results_keep_input_order_and_node_before_score() {
    let mut second = minimal_node();
    second.id = "second".into();
    assert_eq!(search_results_json(&[
        SearchResult { node: minimal_node(), score: 12.5 },
        SearchResult { node: second, score: 1e21 },
    ]), r#"[
  {
    "node": {
      "id": "id",
      "kind": "function",
      "name": "name",
      "qualifiedName": "pkg::name",
      "filePath": "src/a.rs",
      "language": "rust",
      "startLine": 1,
      "endLine": 2,
      "startColumn": 0,
      "endColumn": 4,
      "visibility": null,
      "isExported": false,
      "isAsync": false,
      "isStatic": false,
      "isAbstract": false,
      "updatedAt": 7
    },
    "score": 12.5
  },
  {
    "node": {
      "id": "second",
      "kind": "function",
      "name": "name",
      "qualifiedName": "pkg::name",
      "filePath": "src/a.rs",
      "language": "rust",
      "startLine": 1,
      "endLine": 2,
      "startColumn": 0,
      "endColumn": 4,
      "visibility": null,
      "isExported": false,
      "isAsync": false,
      "isStatic": false,
      "isAbstract": false,
      "updatedAt": 7
    },
    "score": 1e+21
  }
]"#);
}

#[test]
fn scores_use_javascript_number_and_nonfinite_rendering() {
    // The replacement values are from JSON.stringify([1, 1e21, 12.5, 1e-7, -0, NaN, Infinity, -Infinity], null, 2).
    for (score, text) in [
        (1.0, "1"), (1e21, "1e+21"), (12.5, "12.5"), (1e-7, "1e-7"),
        (-0.0, "0"), (f64::NAN, "null"), (f64::INFINITY, "null"), (f64::NEG_INFINITY, "null"),
    ] {
        let expected = MINIMAL.replace("\"score\": 1", &format!("\"score\": {text}"));
        assert_eq!(search_results_json(&[SearchResult { node: minimal_node(), score }]), expected, "score {score:?}");
    }
}

#[test]
fn timestamp_is_rounded_to_the_javascript_number() {
    let mut node = minimal_node();
    node.updated_at = 9_007_199_254_740_993;
    // JSON.stringify(9007199254740993, null, 2) yields 9007199254740992.
    let expected = MINIMAL.replace("\"updatedAt\": 7", "\"updatedAt\": 9007199254740992");
    assert_eq!(search_results_json(&[SearchResult { node, score: 1.0 }]), expected);
}

#[test]
fn strings_follow_json_stringify_escaping() {
    let mut node = minimal_node();
    node.name = "\"\\\n\t\u{1}\u{1f}\u{7f}\u{2028}é".into();
    // JSON.stringify(String.fromCharCode(34,92,10,9,1,31,127,8232,233), null, 2).
    let expected = MINIMAL.replace("\"name\": \"name\"", concat!("\"name\": \"", r#"\"\\\n\t\u0001\u001f"#, "\u{7f}\u{2028}é\""));
    assert_eq!(search_results_json(&[SearchResult { node, score: 1.0 }]), expected);
}
