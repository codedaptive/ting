// codechi:test zut
use persistence_kit::{StorageRow, TypedValue};

use super::row_text::row_text;

#[test]
fn a_text_column_reads_and_anything_else_names_the_column() {
    let row = StorageRow::from_pairs([
        ("n", TypedValue::Int(7)),
        ("t", TypedValue::Text("x".into())),
    ]);
    assert_eq!(row_text(&row, "tbl", "t"), Ok("x".to_string()));
    assert!(row_text(&row, "tbl", "n").unwrap_err().contains("tbl.n"));
}
