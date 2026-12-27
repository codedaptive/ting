// codechi:test zut
//! `FileRecord` JSON shape.

use super::{FileRecord, Language};

#[test]
fn a_record_round_trips_with_camel_case_keys() {
    let record = FileRecord {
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
    };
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
        }
    );
}
