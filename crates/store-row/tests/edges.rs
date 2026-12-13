use shared_model::{Edge, EdgeKind};
use store_row::{edge_from_row, edge_to_columns, ColumnSource, SqlValue};

#[test]
fn missing_coordinates_deduplicate_and_legacy_nulls_still_decode() {
    let edge = Edge {
        source: "a".into(),
        target: "b".into(),
        kind: EdgeKind::Calls,
        metadata: None,
        line: None,
        column: Some(0),
        provenance: None,
    };
    let mut row = edge_to_columns(&edge).unwrap();
    assert_eq!(row.column("line"), Some(&SqlValue::Integer(-1)));
    assert_eq!(edge_from_row(&row[..]).unwrap(), edge);
    row.iter_mut().find(|(key, _)| *key == "line").unwrap().1 = SqlValue::Null;
    assert_eq!(edge_from_row(&row[..]).unwrap(), edge);
}

#[test]
fn broken_optional_metadata_is_ignored_but_bad_required_kinds_fail() {
    let mut row = [
        ("source", SqlValue::Text("a".into())),
        ("target", SqlValue::Text("b".into())),
        ("kind", SqlValue::Text("calls".into())),
        ("metadata", SqlValue::Null),
        ("line", SqlValue::Null),
        ("col", SqlValue::Null),
        ("provenance", SqlValue::Null),
    ];
    for value in ["broken", "[]", "null", ""] {
        row[3].1 = SqlValue::Text(value.into());
        assert_eq!(edge_from_row(&row[..]).unwrap().metadata, None);
    }
    row[2].1 = SqlValue::Text("unknown".into());
    assert!(edge_from_row(&row[..]).is_err());
}
