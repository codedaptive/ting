// codechi:test zit
//! `optional_text`.

use super::optional_text;
use crate::row::SqlValue;

#[test]
fn none_is_null_and_empty_text_is_kept() {
    assert_eq!(optional_text(None), SqlValue::Null);
    assert_eq!(optional_text(Some("")), SqlValue::Text(String::new()));
}
