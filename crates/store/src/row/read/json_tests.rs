// codechi:test zit
//! `json`.

use super::json;
use crate::row::SqlValue;

#[test]
fn json_of_the_fields_shape_is_read() {
    let row = vec![("c", SqlValue::Text(r#"["a"]"#.into()))];
    let parsed: Option<Vec<String>> = json(row.as_slice(), "c");
    assert_eq!(parsed, Some(vec!["a".to_string()]));
}

#[test]
fn anything_else_is_none() {
    let values = [
        SqlValue::Null,
        SqlValue::Text(String::new()),
        SqlValue::Text("{".into()),
        SqlValue::Text("{\"a\":1}".into()),
        SqlValue::Integer(5),
    ];
    for value in values {
        let row = vec![("c", value.clone())];
        let parsed: Option<Vec<String>> = json(row.as_slice(), "c");
        assert_eq!(parsed, None, "{value:?}");
    }
}
