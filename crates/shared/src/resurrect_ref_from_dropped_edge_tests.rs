// codechi:test zut
use crate::{resurrect_ref_from_dropped_edge, Edge, EdgeKind, Language, ReferenceKind, UnresolvedReference};
use serde_json::json;

#[test]
fn resurrect_ref_from_dropped_edge_uses_the_original_stamp() {
    let expected = UnresolvedReference {
        from_node_id: "caller".into(),
        reference_name: "h.target".into(),
        reference_kind: ReferenceKind::Edge(EdgeKind::References),
        line: 7,
        column: 3,
        file_path: Some("p".into()),
        language: Some(Language::Typescript),
        candidates: None,
        row_id: None,
    };
    for (stamp, line, column, reference) in [
        (json!({"refName":"h.target", "refKind":"references"}), Some(7), Some(3), Some(expected.clone())),
        (json!({"refName":"h.target"}), None, None, Some(UnresolvedReference {
            reference_kind: ReferenceKind::Edge(EdgeKind::Calls),
            line: 0,
            column: 0,
            ..expected
        })),
        (json!(null), None, None, None),
        (json!({"refName":""}), None, None, None),
    ] {
        let edge = Edge {
            source: "caller".into(),
            target: "hidden".into(),
            kind: EdgeKind::Calls,
            metadata: stamp.as_object().cloned(),
            line,
            column,
            provenance: None,
        };
        assert_eq!(resurrect_ref_from_dropped_edge(&edge, "p", Language::Typescript), reference, "{stamp}");
    }
}
