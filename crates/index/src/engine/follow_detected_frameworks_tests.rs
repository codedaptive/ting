// codechi:test zut
//! Contract tests for the framework delta recorded after sync detection.

use super::follow_detected_frameworks::follow_detected_frameworks;

#[test]
fn zut_missing_at_index_does_not_write() {
    // 4fdda779 src/index.ts:1070-1071
    assert_eq!(follow_detected_frameworks(&["express".into()], None, None), None);
}

#[test]
fn zut_unreadable_at_index_does_not_write() {
    // 4fdda779 src/index.ts:168-176,1070-1071
    for at_index in ["", "not json", "{}", "[1]", "[\"express\",null]"] {
        assert_eq!(follow_detected_frameworks(&["express".into()], Some(at_index), Some("old")), None);
    }
}

#[test]
fn zut_added_frameworks_are_sorted() {
    // 4fdda779 src/index.ts:1066,1072,1074
    assert_eq!(
        follow_detected_frameworks(&["react".into(), "express".into()], Some("[]"), None),
        Some("{\"added\":[\"express\",\"react\"],\"removed\":[]}".into()),
    );
}

#[test]
fn zut_removed_frameworks_follow_index_order() {
    // 4fdda779 src/index.ts:1073-1074
    assert_eq!(
        follow_detected_frameworks(&[], Some("[\"react\",\"express\"]"), None),
        Some("{\"added\":[],\"removed\":[\"react\",\"express\"]}".into()),
    );
}

#[test]
fn zut_added_and_removed_frameworks_are_reported() {
    // 4fdda779 src/index.ts:1072-1074
    assert_eq!(
        follow_detected_frameworks(&["react".into(), "express".into()], Some("[\"vue\",\"express\"]"), None),
        Some("{\"added\":[\"react\"],\"removed\":[\"vue\"]}".into()),
    );
}

#[test]
fn zut_no_change_with_empty_since_does_not_write() {
    // 4fdda779 src/index.ts:1074-1075
    assert_eq!(follow_detected_frameworks(&["express".into()], Some("[\"express\"]"), Some("")), None);
    assert_eq!(follow_detected_frameworks(&[], Some("[]"), None), None);
}

#[test]
fn zut_no_change_clears_nonempty_since() {
    // 4fdda779 src/index.ts:1074-1076
    assert_eq!(
        follow_detected_frameworks(&["express".into()], Some("[\"express\"]"), Some("old delta")),
        Some("".into()),
    );
}

#[test]
fn zut_unchanged_delta_does_not_write() {
    // 4fdda779 src/index.ts:1074-1075
    assert_eq!(
        follow_detected_frameworks(
            &["express".into()], Some("[]"), Some("{\"added\":[\"express\"],\"removed\":[]}"),
        ),
        None,
    );
}
