// codechi:test zut
use persistence_kit::{StorageRow, TypedValue};

use super::row_int::row_int;

#[test]
fn an_int_column_reads_and_anything_else_names_the_column() {
    let row = StorageRow::from_pairs([
        ("n", TypedValue::Int(7)),
        ("t", TypedValue::Text("x".into())),
    ]);
    assert_eq!(row_int(&row, "tbl", "n"), Ok(7));
    assert!(row_int(&row, "tbl", "t").unwrap_err().contains("tbl.t"));
    assert!(row_int(&row, "tbl", "missing")
        .unwrap_err()
        .contains("tbl.missing"));
}
