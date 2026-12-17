// codechi:test zit
//! `sql_row`: Kit values back to storage classes; values no store column holds are errors.

use persistence_kit::{StorageRow, TypedValue};

use super::{sql_row, ColumnSource, RowError, SqlValue};

#[test]
fn integer_text_real_null_and_bool_read_as_their_storage_class() {
    let row = StorageRow::from_pairs([
        ("a", TypedValue::Null),
        ("b", TypedValue::Int(7)),
        ("c", TypedValue::Float(1.5)),
        ("d", TypedValue::Text("x".into())),
        ("e", TypedValue::Bool(true)),
    ]);
    let row = sql_row(row).expect("supported values");
    assert_eq!(row.column("a"), Some(&SqlValue::Null));
    assert_eq!(row.column("b"), Some(&SqlValue::Integer(7)));
    assert_eq!(row.column("c"), Some(&SqlValue::Real(1.5)));
    assert_eq!(row.column("d"), Some(&SqlValue::Text("x".into())));
    assert_eq!(row.column("e"), Some(&SqlValue::Integer(1)));
}

#[test]
fn a_blob_is_unsupported_and_names_its_column() {
    let row = StorageRow::from_pairs([("payload", TypedValue::Blob(vec![1]))]);
    assert_eq!(
        sql_row(row),
        Err(RowError::Unsupported {
            column: "payload".into(),
            found: "blob",
        })
    );
}
