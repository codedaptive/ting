// codechi:test zut
use super::parse_module_config_snapshot;
use std::collections::BTreeMap;

#[test]
fn zut_parse_missing_invalid_and_non_object_snapshots_as_empty() {
    for stored in [
        None,
        Some(""),
        Some("not json"),
        Some("[]"),
        Some("null"),
        Some("42"),
        Some("true"),
        Some(r#""text""#),
    ] {
        assert_eq!(
            parse_module_config_snapshot(stored),
            BTreeMap::new(),
            "{stored:?}"
        );
    }
}

#[test]
fn zut_parse_keeps_only_string_valued_entries() {
    let stored = r#"{"z":"absent","a":"123@stamp","number":1,"null":null,"array":[],"object":{},"bool":true,"empty":""}"#;
    assert_eq!(
        parse_module_config_snapshot(Some(stored)),
        BTreeMap::from([
            ("a".to_string(), "123@stamp".to_string()),
            ("empty".to_string(), "".to_string()),
            ("z".to_string(), "absent".to_string()),
        ])
    );
}
