// codechi:test zit
//! `text`.

use super::text;
use crate::row::RowError;
use crate::row::SqlValue;

#[test]
fn text_is_read_and_another_storage_class_is_an_error() {
    let row = vec![("c", SqlValue::Text("x".into()))];
    assert_eq!(text(row.as_slice(), "c"), Ok("x".to_string()));
    for found in [SqlValue::Integer(3), SqlValue::Null] {
        let row = vec![("c", found.clone())];
        assert_eq!(
            text(row.as_slice(), "c"),
            Err(RowError::WrongType {
                column: "c",
                expected: "text",
                found
            })
        );
    }
}
