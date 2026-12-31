// codechi:test zut
//! `FileRecord` JSON shape.

use super::{FileRecord, Language};

fn record() -> FileRecord {
    FileRecord {
        path: "src/a.rs".into(),
        content_hash: "abc".into(),
        language: Language::Rust,
        size: 120,
        modified_at: 10,
        indexed_at: 20,
        node_count: 4,
        errors: None,
        test_level: None,
        generated: Some(false),
        reads_env: None,
    }
}

#[test]
fn a_record_round_trips_with_camel_case_keys() {
    let record = record();
    let json = serde_json::to_value(&record).unwrap();
    assert_eq!(json["contentHash"], "abc");
    assert_eq!(json["generated"], false);
    assert!(json.get("errors").is_none());
    assert_eq!(serde_json::from_value::<FileRecord>(json).unwrap(), record);
}

#[test]
fn the_default_record_is_empty_and_unknown() {
    assert_eq!(
        FileRecord::default(),
        FileRecord {
            path: "".into(),
            content_hash: "".into(),
            language: Language::Unknown,
            size: 0,
            modified_at: 0,
            indexed_at: 0,
            node_count: 0,
            errors: None,
            test_level: None,
            generated: None,
            reads_env: None,
        }
    );
}

#[test]
fn reads_env_is_carried_as_reads_env_and_null_when_none() {
    let cases: [(Option<bool>, Option<serde_json::Value>); 3] = [
        (Some(true), Some(serde_json::Value::Bool(true))),
        (Some(false), Some(serde_json::Value::Bool(false))),
        (None, Some(serde_json::Value::Null)),
    ];
    for (reads_env, expected) in cases {
        let record = FileRecord { reads_env, ..record() };
        let json = serde_json::to_value(&record).unwrap();
        assert_eq!(json.get("readsEnv").cloned(), expected, "{reads_env:?}");
        assert_eq!(serde_json::from_value::<FileRecord>(json).unwrap(), record, "{reads_env:?}");
    }
}

#[test]
fn json_without_reads_env_reads_as_none() {
    let json = r#"{"path":"a.py","contentHash":"h","language":"python","size":1,"modifiedAt":2,"indexedAt":3,"nodeCount":0}"#;
    assert_eq!(serde_json::from_str::<FileRecord>(json).unwrap().reads_env, None);
}

#[test]
fn the_default_record_has_no_reads_env() {
    assert_eq!(FileRecord::default().reads_env, None);
}
