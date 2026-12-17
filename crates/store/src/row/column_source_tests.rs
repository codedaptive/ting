// codechi:test zit
//! `ColumnSource` over `(column, value)` pairs.

use super::{ColumnSource, SqlValue};

#[test]
fn a_column_is_found_by_name_whatever_its_position() {
    let row = [
        ("b", SqlValue::Integer(2)),
        ("a", SqlValue::Text("x".into())),
    ];
    let row: &[(&str, SqlValue)] = &row;
    assert_eq!(row.column("a"), Some(&SqlValue::Text("x".into())));
    assert_eq!(row.column("b"), Some(&SqlValue::Integer(2)));
    assert_eq!(row.column("c"), None);
}

#[test]
fn a_kit_row_map_is_looked_up_by_name() {
    let row = std::collections::BTreeMap::from([("a".to_string(), SqlValue::Integer(1))]);
    assert_eq!(row.column("a"), Some(&SqlValue::Integer(1)));
    assert_eq!(row.column("b"), None);
}
