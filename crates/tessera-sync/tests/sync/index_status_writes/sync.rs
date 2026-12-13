use super::*;

pub(super) fn cases(cases: &mut crate::Cases) {
    // Fork 4fdda779 src/index.ts:1863-1868.
    cases.check("rit_whole_tree_sync_closes_indexing_and_facts_read_complete", move || {
        let tree = temp_tree("status-sync-close");
        let (root, db) = (tree.root.join("repo"), tree.root.join("index.db"));
        write(&root, FILE, "func main() {}\n");
        let store = build(&root, &db);
        store.set_metadata(INDEX_STATE_KEY, "indexing", 7).unwrap();
        let result = sync_repo(&root, &store, &options(), &mut NoSearchSink, &mut |_| {}, None).unwrap();
        assert!(result.success, "{result:?}");
        assert_eq!(row(&db, INDEX_STATE_KEY), Some(("complete".into(), 1_000)));
        assert_eq!(read_index_status_facts(&store, &root).unwrap().state, Some(IndexState::Complete));
    });

    // Fork 4fdda779 src/index.ts:1863-1868.
    cases.check("rit_named_path_sync_leaves_indexing", move || {
        let tree = temp_tree("status-sync-paths");
        let (root, db) = (tree.root.join("repo"), tree.root.join("index.db"));
        write(&root, FILE, "func main() {}\n");
        let store = build(&root, &db);
        store.set_metadata(INDEX_STATE_KEY, "indexing", 7).unwrap();
        write(&root, FILE, "func main() { print(1) }\n");
        let changes = ChangeSet { changed: vec![FILE.into()], ..ChangeSet::default() };
        let result = sync_paths(&root, &store, &changes, &options(), None, &mut NoSearchSink, &mut |_| {}, None).unwrap();
        assert!(result.success, "{result:?}");
        assert_eq!(result.modified, [FILE]);
        assert_eq!(row(&db, INDEX_STATE_KEY), Some(("indexing".into(), 7)));
    });

    // Fork 4fdda779 src/index.ts:1863-1868.
    cases.check("rit_whole_tree_sync_leaves_failed_and_partial", move || {
        let tree = temp_tree("status-sync-other-states");
        let (root, db) = (tree.root.join("repo"), tree.root.join("index.db"));
        write(&root, FILE, "func main() {}\n");
        let store = build(&root, &db);
        for state in ["failed", "partial"] {
            store.set_metadata(INDEX_STATE_KEY, state, 7).unwrap();
            let result = sync_repo(&root, &store, &options(), &mut NoSearchSink, &mut |_| {}, None).unwrap();
            assert!(result.success, "{result:?}");
            assert_eq!(row(&db, INDEX_STATE_KEY), Some((state.into(), 7)));
        }
    });

    // Fork 4fdda779 src/index.ts:1863-1868 (successful recovery).
    cases.check("rit_cancelled_whole_tree_sync_leaves_indexing", move || {
        let tree = temp_tree("status-sync-cancelled");
        let (root, db) = (tree.root.join("repo"), tree.root.join("index.db"));
        write(&root, FILE, "func main() {}\n");
        let store = build(&root, &db);
        store.set_metadata(INDEX_STATE_KEY, "indexing", 7).unwrap();
        write(&root, FILE, "func main() { print(1) }\n");
        let cancelled = AtomicBool::new(true);
        let result = sync_repo(&root, &store, &options(), &mut NoSearchSink, &mut |_| {}, Some(&cancelled)).unwrap();
        assert!(!result.success && result.cancelled, "{result:?}");
        assert_eq!(row(&db, INDEX_STATE_KEY), Some(("indexing".into(), 7)));
    });

    // Fork 4fdda779 src/index.ts:1065-1078,1250.
    cases.check("rit_sync_stamps_detected_framework_change_and_facts_report_it", move || {
        let tree = temp_tree("status-sync-frameworks");
        let (root, db) = (tree.root.join("repo"), tree.root.join("index.db"));
        write(&root, FILE, "func main() {}\n");
        let store = build(&root, &db);
        write(&root, FILE, "import Vapor\nfunc main() { print(1) }\n");
        let result = sync_repo(&root, &store, &options(), &mut NoSearchSink, &mut |_| {}, None).unwrap();
        assert!(result.success, "{result:?}");
        assert_eq!(result.modified, [FILE]);
        assert_eq!(row(&db, FRAMEWORKS_SINCE_INDEX_KEY), Some(("{\"added\":[\"vapor\"],\"removed\":[]}".into(), 1_000)));
        let facts = read_index_status_facts(&store, &root).unwrap();
        let change = facts.frameworks_changed.unwrap();
        assert_eq!(change.added, ["vapor"]);
        assert!(change.removed.is_empty());
    });

    // Fork 4fdda779 src/index.ts:1065-1078,1250.
    cases.check("rit_sync_extracting_nothing_leaves_framework_change_untouched", move || {
        let tree = temp_tree("status-sync-no-extraction");
        let (root, db) = (tree.root.join("repo"), tree.root.join("index.db"));
        write(&root, FILE, "func main() {}\n");
        let store = build(&root, &db);
        store.set_metadata(FRAMEWORKS_SINCE_INDEX_KEY, "{\"added\":[\"vapor\"],\"removed\":[]}", 7).unwrap();
        let result = sync_repo(&root, &store, &options(), &mut NoSearchSink, &mut |_| {}, None).unwrap();
        assert!(result.success, "{result:?}");
        assert!(result.added.is_empty() && result.modified.is_empty(), "{result:?}");
        assert_eq!(row(&db, FRAMEWORKS_SINCE_INDEX_KEY), Some(("{\"added\":[\"vapor\"],\"removed\":[]}".into(), 7)));
    });
}
