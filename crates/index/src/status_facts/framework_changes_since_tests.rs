// codechi:test zit
use super::{framework_changes_since, FrameworkChanges};

#[test]
fn zut_since_only_added() {
    // fork index.ts:1097-1117
    assert_eq!(framework_changes_since(Some(r#"{"added":["react"]}"#), None, || panic!("not detected")),
        Some(FrameworkChanges { added: vec!["react".into()], removed: vec![] }));
}

#[test]
fn zut_since_only_removed() {
    // fork index.ts:1097-1117
    assert_eq!(framework_changes_since(Some(r#"{"removed":["vue"]}"#), None, || panic!("not detected")),
        Some(FrameworkChanges { added: vec![], removed: vec!["vue".into()] }));
}

#[test]
fn zut_since_empty() {
    // fork index.ts:1101-1108
    assert_eq!(framework_changes_since(Some(""), None, || panic!("not detected")), None);
}

#[test]
fn zut_since_garbage() {
    // fork index.ts:1101-1108
    assert_eq!(framework_changes_since(Some("not json"), None, || panic!("not detected")), None);
}

#[test]
fn zut_since_non_array_fields() {
    // fork index.ts:1098-1106
    assert_eq!(framework_changes_since(Some(r#"{"added":"react","removed":42}"#), None, || panic!("not detected")), None);
}

#[test]
fn zut_since_skips_non_string_entries() {
    // fork index.ts:1098-1106
    assert_eq!(framework_changes_since(Some(r#"{"added":[false,"react",null],"removed":[7,"vue"]}"#), None, || panic!("not detected")),
        Some(FrameworkChanges { added: vec!["react".into()], removed: vec!["vue".into()] }));
}

#[test]
fn zut_absent_at_index_does_not_detect() {
    // fork index.ts:168-176, 1109-1115
    assert_eq!(framework_changes_since(None, None, || panic!("detection called")), None);
}

#[test]
fn zut_empty_at_index_does_not_detect() {
    // fork index.ts:168-176, 1109-1115
    assert_eq!(framework_changes_since(None, Some(""), || panic!("detection called")), None);
}

#[test]
fn zut_empty_list_at_index_detects() {
    assert_eq!(framework_changes_since(None, Some("[]"), || Some(vec!["react".into()])),
        Some(FrameworkChanges { added: vec!["react".into()], removed: vec![] }));
}

#[test]
fn zut_non_string_at_index_does_not_detect() {
    // fork index.ts:168-176, 1109-1115
    assert_eq!(framework_changes_since(None, Some(r#"["vue",2]"#), || panic!("detection called")), None);
}

#[test]
fn zut_detects_added_and_removed() {
    assert_eq!(framework_changes_since(None, Some(r#"["vue","shared"]"#), || Some(vec!["react".into(), "shared".into()])),
        Some(FrameworkChanges { added: vec!["react".into()], removed: vec!["vue".into()] }));
}

#[test]
fn zut_union_deduplicates_and_sorts() {
    assert_eq!(framework_changes_since(Some(r#"{"added":["z","a","z"],"removed":["y","b","y"]}"#),
        Some(r#"["y","c"]"#), || Some(vec!["z".into(), "d".into()])),
        Some(FrameworkChanges { added: vec!["a".into(), "d".into(), "z".into()], removed: vec!["b".into(), "c".into(), "y".into()] }));
}

#[test]
fn zut_unchanged_frameworks_return_none() {
    assert_eq!(framework_changes_since(None, Some(r#"["vue","react"]"#), || Some(vec!["react".into(), "vue".into()])), None);
}

#[test]
fn zut_frameworks_not_read_are_not_compared() {
    for (since, expected) in [
        (None, None),
        (Some(r#"{"added":["vue"]}"#), Some(FrameworkChanges { added: vec!["vue".into()], removed: vec![] })),
    ] {
        assert_eq!(framework_changes_since(since, Some(r#"["react"]"#), || None), expected, "{since:?}");
    }
}
