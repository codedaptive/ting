// codechi:test rit
//! `edge_to_columns`: the fork's insert conventions for `edges`.

use super::{edge_to_columns, ColumnSource, SqlValue};
use ::shared::Edge;
use ::shared::EdgeKind;
use ::shared::Provenance;

pub(super) fn bare_edge() -> Edge {
    Edge {
        source: "a".into(),
        target: "b".into(),
        kind: EdgeKind::Calls,
        metadata: None,
        line: None,
        column: None,
        provenance: None,
    }
}

#[test]
fn writes_every_column_of_the_table() {
    let names: Vec<&str> = edge_to_columns(&bare_edge())
        .expect("encodes")
        .iter()
        .map(|(name, _)| *name)
        .collect();
    assert_eq!(
        names,
        [
            "source",
            "target",
            "kind",
            "metadata",
            "line",
            "col",
            "provenance"
        ]
    );
}

#[test]
fn unset_optionals_are_null_and_absent_coordinates_are_minus_one() {
    let columns = edge_to_columns(&bare_edge()).expect("encodes");
    let row = columns.as_slice();
    for column in ["metadata", "provenance"] {
        assert_eq!(row.column(column), Some(&SqlValue::Null), "{column}");
    }
    // NOT NULL with -1, so the table's unique constraint folds coordinate-less duplicates (ABSENT_COORDINATE).
    for column in ["line", "col"] {
        assert_eq!(row.column(column), Some(&SqlValue::Integer(-1)), "{column}");
    }
}

#[test]
fn metadata_keeps_its_key_order_and_coordinates_are_integers() {
    let metadata = serde_json::json!({ "synthesizedBy": "event-emitter", "registeredAt": "wiring.ts:12", "a": 1 });
    let edge = Edge {
        metadata: metadata.as_object().cloned(),
        line: Some(2),
        column: Some(0),
        provenance: Some(Provenance::TreeSitter),
        ..bare_edge()
    };
    let columns = edge_to_columns(&edge).expect("encodes");
    let row = columns.as_slice();
    assert_eq!(
        row.column("metadata"),
        Some(&SqlValue::Text(
            r#"{"synthesizedBy":"event-emitter","registeredAt":"wiring.ts:12","a":1}"#.into()
        ))
    );
    assert_eq!(row.column("line"), Some(&SqlValue::Integer(2)));
    assert_eq!(row.column("col"), Some(&SqlValue::Integer(0)));
    assert_eq!(
        row.column("provenance"),
        Some(&SqlValue::Text("tree-sitter".into()))
    );
}
