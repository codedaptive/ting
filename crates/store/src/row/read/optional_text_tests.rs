// codechi:test zit
//! `optional_text`.

use super::optional_text;
use crate::row::SqlValue;

#[test]
fn absent_and_null_are_none_and_empty_text_is_kept() {
    let row = vec![("c", SqlValue::Null), ("e", SqlValue::Text(String::new()))];
    assert_eq!(optional_text(row.as_slice(), "c"), Ok(None));
    assert_eq!(optional_text(row.as_slice(), "missing"), Ok(None));
    assert_eq!(optional_text(row.as_slice(), "e"), Ok(Some(String::new())));
}
