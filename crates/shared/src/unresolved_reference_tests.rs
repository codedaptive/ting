use super::{EdgeKind, Language, ReferenceKind, UnresolvedReference};

#[test]
fn a_reference_round_trips() {
    let mut reference = UnresolvedReference {
        from_node_id: "n1".into(),
        reference_name: "helper".into(),
        reference_kind: ReferenceKind::Edge(EdgeKind::Calls),
        line: 5,
        column: 8,
        file_path: Some("src/a.ts".into()),
        language: Some(Language::Typescript),
        candidates: Some(vec!["src/b.ts::helper".into()]),
        row_id: None,
        type_line: None,
        type_column: None,
    };
    for (line, column, expected_line, expected_column) in [
        (Some(3), Some(12), Some(serde_json::json!(3)), Some(serde_json::json!(12))),
        (None, None, None, None),
    ] {
        reference.type_line = line;
        reference.type_column = column;
        let json = serde_json::to_value(&reference).unwrap();
        assert_eq!(json["referenceKind"], "calls");
        assert!(json.get("rowId").is_none());
        assert_eq!(json.get("typeLine"), expected_line.as_ref());
        assert_eq!(json.get("typeColumn"), expected_column.as_ref());
        assert_eq!(serde_json::from_value::<UnresolvedReference>(json).unwrap(), reference);
    }
}
