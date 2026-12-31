// codechi:test zit
//! Compare text and numeric implicit coercion against the supplied SQL predicate on SQLite.

use std::collections::HashSet;

use super::{json_ref_name::json_ref_name, through_names::through_names};
use crate::row::SqlValue;

#[test]
fn resurrect_imports_through_predicate_matches_sqlite_scalar_casts_and_nuls() {
    let db = rusqlite::Connection::open_in_memory().unwrap();
    let names = [
        "",
        "x",
        "1",
        "12",
        "0",
        "-1",
        "-12",
        "-0",
        "9",
        "123456789012345",
    ];
    let wanted: HashSet<_> = names.iter().copied().collect();
    let names_json = serde_json::to_string(&names).unwrap();
    let mut metadata: Vec<String> = [
        "null",
        "true",
        "false",
        "1",
        "12",
        "1.25",
        "12.5",
        "1.0",
        "-0.0",
        "-0.25",
        "1e-5",
        "0.00001",
    ]
    .iter()
    .map(|value| format!("{{\"refName\":{value}}}"))
    .collect();
    for name in ["x", "x.y", ".x", "x\0a.y", "\0x.y", "12.5", "é.y"] {
        metadata.push(serde_json::json!({"refName":name}).to_string());
    }
    for metadata in metadata {
        let expected: bool = db.query_row(
            "SELECT coalesce(ref_name IN (SELECT value FROM json_each(?2)) OR (instr(ref_name, '.') > 1 AND substr(ref_name, 1, instr(ref_name, '.') - 1) IN (SELECT value FROM json_each(?2))), 0) FROM (SELECT json_extract(?1, '$.refName') AS ref_name)",
            rusqlite::params![metadata, names_json], |row| row.get(0),
        ).unwrap();
        let value = json_ref_name(&metadata).unwrap_or(SqlValue::Null);
        assert_eq!(through_names(&value, &wanted), expected, "{metadata}");
    }
    // These REALs' SQLite answer depends on the linked SQLite's float-to-text formatting, so it is pinned here.
    for (number, expected) in [
        ("1e15", true),
        ("1e14", false),
        ("123456789012345.0", true),
        ("9.999999999999999e14", true),
        ("-1e20", true),
        ("1e999", false),
    ] {
        let metadata = format!("{{\"refName\":{number}}}");
        let value = json_ref_name(&metadata).unwrap_or(SqlValue::Null);
        assert_eq!(through_names(&value, &wanted), expected, "{metadata}");
    }
}
