// codechi:test zit
//! Required projected text is borrowed; missing, null and other values are errors.

use std::collections::BTreeMap;

use super::text_column::text_column;
use crate::database::StoreError;
use crate::row::RowError;
use crate::row::SqlValue;

#[test]
fn resurrect_reads_text_column_accepts_text_and_rejects_other_storage_classes() {
    let row = BTreeMap::from([("name".into(), SqlValue::Text("x".into()))]);
    assert_eq!(text_column(&row, "name").unwrap(), "x");
    assert!(matches!(
        text_column(&row, "missing"),
        Err(StoreError::Row(RowError::WrongType {
            column: "missing",
            ..
        }))
    ));
    for value in [SqlValue::Null, SqlValue::Integer(3)] {
        let row = BTreeMap::from([("name".into(), value)]);
        assert!(matches!(
            text_column(&row, "name"),
            Err(StoreError::Row(RowError::WrongType { column: "name", .. }))
        ));
    }
}
