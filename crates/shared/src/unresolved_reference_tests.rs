// codechi:test zit
use super::{EdgeKind, Language, ReferenceKind, UnresolvedReference};

#[test]
fn a_reference_round_trips() {
    let reference = UnresolvedReference {
        from_node_id: "n1".into(),
        reference_name: "helper".into(),
        reference_kind: ReferenceKind::Edge(EdgeKind::Calls),
        line: 5,
        column: 8,
        file_path: Some("src/a.ts".into()),
        language: Some(Language::Typescript),
        candidates: Some(vec!["src/b.ts::helper".into()]),
        row_id: None,
    };
    let json = serde_json::to_value(&reference).unwrap();
    assert_eq!(json["referenceKind"], "calls");
    assert!(json.get("rowId").is_none());
    assert_eq!(
        serde_json::from_value::<UnresolvedReference>(json).unwrap(),
        reference
    );
}
