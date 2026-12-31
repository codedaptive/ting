// codechi:test zut
use super::sync_frameworks::SyncFrameworks::{Detected, NotDetected, Recorded};
use super::sync_frameworks_warnings::sync_frameworks_warnings;

#[test]
fn zut_sync_frameworks_warnings_marks_only_recorded_frameworks_as_unread() {
    for (frameworks, expected) in [
        (
            Recorded(vec!["react".to_string()]),
            vec!["frameworks not read: sparse membership not read; extracted with the frameworks recorded at the last index"],
        ),
        (Detected(vec!["react".to_string()]), vec![]),
        (NotDetected, vec![]),
    ] {
        assert_eq!(sync_frameworks_warnings(&frameworks), expected, "{frameworks:?}");
    }
}
