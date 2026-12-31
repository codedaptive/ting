// codechi:test rit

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
            "provenance",
            "ref_name",
            "ref_name_tail",
            "ref_member_tail",
        ]
    );
}

#[test]
fn records_only_string_reference_names_and_their_tails() {
    use serde_json::json;
    for (metadata, expected) in [
        (json!({"refName": "mod::run"}), [Some("mod::run"), Some("run"), Some("mod::run")]),
        (json!({"refName": "util.greet"}), [Some("util.greet"), Some("greet"), Some("greet")]),
        (
            json!({"refName": "snippets/price.liquid", "refKind": "references"}),
            [Some("snippets/price.liquid"), Some("price.liquid"), Some("liquid")],
        ),
        (
            json!({"refName": "lazy-import:./pages/Team", "refKind": 7}),
            [Some("lazy-import:./pages/Team"), Some("module:Team"), Some("/pages/Team")],
        ),
        (json!(null), [None; 3]),
        (json!({"refName": 7}), [None; 3]),
    ] {
        let edge = Edge { metadata: metadata.as_object().cloned(), ..bare_edge() };
        let columns = edge_to_columns(&edge).unwrap();
        for (key, value) in ["ref_name", "ref_name_tail", "ref_member_tail"].into_iter().zip(expected) {
            let wanted = value.map_or(SqlValue::Null, |s| SqlValue::Text(s.into()));
            assert_eq!(columns.as_slice().column(key), Some(&wanted), "{metadata} {key}");
        }
    }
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
