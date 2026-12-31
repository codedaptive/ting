// codechi:test rit
//! `edge_from_row`: the fork's `rowToEdge`, and round trips through `edge_to_columns`.

use super::edge_to_columns_tests::bare_edge;
use super::{edge_from_row, edge_to_columns, SqlValue};
use ::shared::Edge;
use ::shared::EdgeKind;
use ::shared::Provenance;

#[test]
fn edges_round_trip() {
    let full = Edge {
        kind: EdgeKind::Contains,
        metadata: serde_json::json!({ "z": [1, 2], "a": { "b": null } })
            .as_object()
            .cloned(),
        line: Some(153),
        column: Some(12),
        provenance: Some(Provenance::Heuristic),
        ..bare_edge()
    };
    for edge in [bare_edge(), full] {
        assert_eq!(
            edge_from_row(edge_to_columns(&edge).expect("encodes").as_slice()),
            Ok(edge)
        );
    }
}

#[test]
fn a_stored_minus_one_coordinate_reads_as_none_and_null_too() {
    for value in [SqlValue::Integer(-1), SqlValue::Null] {
        let mut columns = edge_to_columns(&bare_edge()).expect("encodes");
        columns[4].1 = value.clone();
        columns[5].1 = value.clone();
        let edge = edge_from_row(columns.as_slice()).expect("a valid row");
        assert_eq!((edge.line, edge.column), (None, None), "{value:?}");
    }
}

#[test]
fn the_row_id_is_not_read() {
    let mut columns = vec![("id", SqlValue::Integer(7))];
    columns.extend(edge_to_columns(&bare_edge()).expect("encodes"));
    assert_eq!(edge_from_row(columns.as_slice()), Ok(bare_edge()));
}

#[test]
fn metadata_that_is_not_a_json_object_reads_as_none() {
    // The fork's migrations-synthesis-json cases: unowned metadata is an ordinary edge.
    for value in ["broken json {{{", "null", "[]", ""] {
        let mut columns = edge_to_columns(&bare_edge()).expect("encodes");
        columns[3].1 = SqlValue::Text(value.into());
        assert_eq!(
            edge_from_row(columns.as_slice()).map(|e| e.metadata),
            Ok(None),
            "{value:?}"
        );
    }
    let mut columns = edge_to_columns(&bare_edge()).expect("encodes");
    columns[3].1 = SqlValue::Text(r#"{"registeredAt":"wiring.ts:1"}"#.into());
    let metadata = edge_from_row(columns.as_slice())
        .expect("a valid row")
        .metadata
        .expect("an object");
    assert_eq!(metadata["registeredAt"], "wiring.ts:1");
}
