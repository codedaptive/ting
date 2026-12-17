// codechi:test rit
use super::edge_with_provenance;
use ::shared::{Edge, EdgeKind, Provenance};
use ::tool_support::handlers::test_graph::edge;
use serde_json::json;

#[test]
fn own_fields_then_provenance_or_null() {
    let cases: [(&str, Edge, &str); 3] = [
        (
            "provenance unset",
            edge("x", "t", EdgeKind::Calls),
            r#"{"source":"x","target":"t","kind":"calls","provenance":null}"#,
        ),
        (
            "provenance set, with a line",
            Edge { line: Some(3), provenance: Some(Provenance::TreeSitter), ..edge("t", "t", EdgeKind::Calls) },
            r#"{"source":"t","target":"t","kind":"calls","line":3,"provenance":"tree-sitter"}"#,
        ),
        (
            "metadata kept before provenance",
            Edge {
                metadata: json!({"resolvedBy": "exact-match"}).as_object().cloned(),
                ..edge("x", "t", EdgeKind::References)
            },
            r#"{"source":"x","target":"t","kind":"references","metadata":{"resolvedBy":"exact-match"},"provenance":null}"#,
        ),
    ];
    for (label, edge, expected) in cases {
        let actual = serde_json::to_string(&edge_with_provenance(&edge)).unwrap();
        assert_eq!(actual, expected, "{label}");
    }
}
