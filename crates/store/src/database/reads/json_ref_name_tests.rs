// codechi:test zit
//! refName extraction is checked against SQLite's SQL-result storage class and JSON text spelling.

use super::json_ref_name::json_ref_name;

#[test]
fn resurrect_imports_json_text_matches_sqlite_including_first_duplicate_key() {
    let db = rusqlite::Connection::open_in_memory().unwrap();
    for metadata in [
        r#"{"refName":"a.b"}"#,
        r#"{"refName":""}"#,
        r#"{"refName":null}"#,
        r#"{"refName":42}"#,
        r#"{"refName":1.25}"#,
        r#"{"refName":true}"#,
        r#"{"refName":false}"#,
        "{}",
        "[]",
        "null",
        "bad json",
        r#"{"refName": { "z": 1e+02, "a": [true, "a b", "a\/b", "A"] }}"#,
        r#"{"refName": [ 1.00, -0, { "b":2,"a":1 } ]}"#,
        r#"{"refName":"first","refName":"last"}"#,
        r#"{"refName":null,"refName":"last"}"#,
        r#"{"nested":{"refName":"wrong"},"refName":"right"}"#,
        r#"{"other":1e999,"refName":"large"}"#,
        r#"{"refName":"bad",}"#,
    ] {
        let expected: Option<String> = db
            .query_row(
                "SELECT CASE WHEN typeof(value) = 'text' THEN value END FROM \
             (SELECT CASE WHEN json_valid(?1) THEN json_extract(?1, '$.refName') END AS value)",
                [metadata],
                |row| row.get(0),
            )
            .unwrap();
        let actual = match json_ref_name(metadata) {
            Some(crate::row::SqlValue::Text(value)) => Some(value),
            _ => None,
        };
        assert_eq!(actual, expected, "{metadata}");
    }
}
