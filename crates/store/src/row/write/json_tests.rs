// codechi:test zit
//! `json`.

use std::collections::BTreeMap;

use super::json;
use crate::row::RowError;
use crate::row::SqlValue;

#[test]
fn json_is_compact_and_none_is_null() {
    assert_eq!(
        json("c", Some(&vec!["a", "b"])),
        Ok(SqlValue::Text(r#"["a","b"]"#.into()))
    );
    assert_eq!(
        json("c", Some(&Vec::<String>::new())),
        Ok(SqlValue::Text("[]".into()))
    );
    assert_eq!(json("c", None::<&Vec<String>>), Ok(SqlValue::Null));
}

#[test]
fn a_value_json_cannot_hold_is_an_error_naming_the_column() {
    // JSON object keys must be strings.
    let map = BTreeMap::from([(vec![1u8], 1)]);
    assert!(matches!(
        json("c", Some(&map)),
        Err(RowError::Unencodable { column: "c", .. })
    ));
}
