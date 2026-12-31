// codechi:test rit
//! Store-backed tests for recording frameworks detected by sync.

mod integration {
    use super::super::engine_test_support::hand_store;
    use super::super::follow_sync_frameworks::follow_sync_frameworks;
    use crate::status_facts::FRAMEWORKS_AT_INDEX_KEY;
    use crate::status_facts::FRAMEWORKS_SINCE_INDEX_KEY;

    #[test]
    fn rit_no_detection_leaves_stale_since_unchanged() {
        // Fork 4fdda779 src/index.ts:1065-1078, 1250.
        let (_dir, store) = hand_store("follow-frameworks-none", &[], &[]);
        store.set_metadata(FRAMEWORKS_AT_INDEX_KEY, "[]", 1).unwrap();
        store.set_metadata(FRAMEWORKS_SINCE_INDEX_KEY, "x", 1).unwrap();
        follow_sync_frameworks(&store, None, 17);
        assert_eq!(store.metadata(FRAMEWORKS_SINCE_INDEX_KEY).unwrap().as_deref(), Some("x"));
    }

    #[test]
    fn rit_missing_index_frameworks_leaves_since_unchanged() {
        // Fork 4fdda779 src/index.ts:1065-1078, 1250.
        let (_dir, store) = hand_store("follow-frameworks-no-index", &[], &[]);
        store.set_metadata(FRAMEWORKS_SINCE_INDEX_KEY, "x", 1).unwrap();
        follow_sync_frameworks(&store, Some(&["vapor".into()]), 17);
        assert_eq!(store.metadata(FRAMEWORKS_SINCE_INDEX_KEY).unwrap().as_deref(), Some("x"));
    }

    #[test]
    fn rit_detected_framework_is_recorded_as_added() {
        // Fork 4fdda779 src/index.ts:1065-1078, 1250.
        let (_dir, store) = hand_store("follow-frameworks-added", &[], &[]);
        store.set_metadata(FRAMEWORKS_AT_INDEX_KEY, "[]", 1).unwrap();
        follow_sync_frameworks(&store, Some(&["vapor".into()]), 17);
        assert_eq!(
            store.metadata(FRAMEWORKS_SINCE_INDEX_KEY).unwrap().as_deref(),
            Some(r#"{"added":["vapor"],"removed":[]}"#),
        );
    }

    #[test]
    fn rit_matching_empty_frameworks_clear_stale_since() {
        // Fork 4fdda779 src/index.ts:1065-1078, 1250.
        let (_dir, store) = hand_store("follow-frameworks-clear", &[], &[]);
        store.set_metadata(FRAMEWORKS_AT_INDEX_KEY, "[]", 1).unwrap();
        store.set_metadata(FRAMEWORKS_SINCE_INDEX_KEY, "x", 1).unwrap();
        follow_sync_frameworks(&store, Some(&[]), 17);
        assert_eq!(store.metadata(FRAMEWORKS_SINCE_INDEX_KEY).unwrap().as_deref(), Some(""));
    }
}
