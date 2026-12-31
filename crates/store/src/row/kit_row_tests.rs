// codechi:test zit
//! `KitRow`: Kit values as storage classes, the first unsupported column an error, columns found by name.

use std::collections::BTreeMap;

use persistence_kit::{StorageRow, TypedValue};

use super::{ColumnSource, KitRow, RowError, SqlValue};

#[test]
fn from_kit_converts_each_storage_class_and_names_the_first_unsupported_column() {
    let cases: Vec<(&str, Vec<(&str, TypedValue)>, Result<Vec<(&str, SqlValue)>, RowError>)> = vec![
        (
            "every supported class",
            vec![
                ("a", TypedValue::Null),
                ("b", TypedValue::Int(7)),
                ("c", TypedValue::Float(1.5)),
                ("d", TypedValue::Text("x".into())),
                ("e", TypedValue::Bool(true)),
                ("f", TypedValue::Bool(false)),
            ],
            Ok(vec![
                ("a", SqlValue::Null),
                ("b", SqlValue::Integer(7)),
                ("c", SqlValue::Real(1.5)),
                ("d", SqlValue::Text("x".into())),
                ("e", SqlValue::Integer(1)),
                ("f", SqlValue::Integer(0)),
            ]),
        ),
        ("no columns", vec![], Ok(vec![])),
        (
            "a blob",
            vec![("payload", TypedValue::Blob(vec![1]))],
            Err(RowError::Unsupported { column: "payload".into(), found: "blob" }),
        ),
        (
            "two blobs among good columns: the first by name",
            vec![
                ("z", TypedValue::Blob(vec![2])),
                ("a", TypedValue::Int(1)),
                ("m", TypedValue::Blob(vec![1])),
            ],
            Err(RowError::Unsupported { column: "m".into(), found: "blob" }),
        ),
    ];
    for (case, input, expected) in cases {
        let got = KitRow::from_kit(StorageRow::from_pairs(input));
        match expected {
            Ok(pairs) => {
                let row = got.unwrap_or_else(|error| panic!("{case}: {error}"));
                for (name, value) in &pairs {
                    assert_eq!(row.column(name), Some(value), "{case}: column {name}");
                }
                let expected: Vec<(String, SqlValue)> =
                    pairs.into_iter().map(|(name, value)| (name.to_string(), value)).collect();
                assert_eq!(row.into_pairs(), expected, "{case}: pairs in name order");
            }
            Err(error) => assert_eq!(got, Err(error), "{case}"),
        }
    }
}

#[test]
fn column_answers_as_the_btreemap_does_for_present_and_absent_names() {
    let columns = [
        ("bravo", TypedValue::Int(2)),
        ("delta", TypedValue::Text("d".into())),
        ("foxtrot", TypedValue::Null),
        ("hotel", TypedValue::Float(8.5)),
        ("juliet", TypedValue::Bool(true)),
        ("lima", TypedValue::Int(12)),
        ("november", TypedValue::Text("n".into())),
    ];
    let row = KitRow::from_kit(StorageRow::from_pairs(columns.clone())).expect("supported values");
    let map: BTreeMap<String, SqlValue> = BTreeMap::from([
        ("bravo".to_string(), SqlValue::Integer(2)),
        ("delta".to_string(), SqlValue::Text("d".into())),
        ("foxtrot".to_string(), SqlValue::Null),
        ("hotel".to_string(), SqlValue::Real(8.5)),
        ("juliet".to_string(), SqlValue::Integer(1)),
        ("lima".to_string(), SqlValue::Integer(12)),
        ("november".to_string(), SqlValue::Text("n".into())),
    ]);
    let cases: [(&str, Option<SqlValue>); 13] = [
        ("bravo", Some(SqlValue::Integer(2))),
        ("delta", Some(SqlValue::Text("d".into()))),
        ("foxtrot", Some(SqlValue::Null)),
        ("hotel", Some(SqlValue::Real(8.5))),
        ("juliet", Some(SqlValue::Integer(1))),
        ("lima", Some(SqlValue::Integer(12))),
        ("november", Some(SqlValue::Text("n".into()))),
        ("alpha", None),
        ("", None),
        ("charlie", None),
        ("kilo", None),
        ("brav", None),
        ("zulu", None),
    ];
    for (name, expected) in cases {
        assert_eq!(row.column(name), expected.as_ref(), "KitRow column {name:?}");
        assert_eq!(map.column(name), expected.as_ref(), "BTreeMap column {name:?}");
    }
}
