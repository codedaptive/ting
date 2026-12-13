use super::*;

pub(super) fn cases(cases: &mut crate::Cases) {
    // Fork 4fdda779 src/index.ts:915-944.
    cases.check("rit_clean_build_stores_complete_and_facts_read_complete", move || {
        let tree = temp_tree("status-build-complete");
        let (root, db) = (tree.root.join("repo"), tree.root.join("index.db"));
        write(&root, FILE, "func main() {}\n");
        let store = build(&root, &db);
        assert_eq!(row(&db, INDEX_STATE_KEY), Some(("complete".into(), 1_000)));
        assert_eq!(read_index_status_facts(&store, &root).unwrap().state, Some(IndexState::Complete));
    });

    // Fork 4fdda779 src/index.ts:709-713.
    cases.check("rit_build_exposes_indexing_during_parsing", move || {
        let tree = temp_tree("status-build-parsing");
        let (root, db) = (tree.root.join("repo"), tree.root.join("index.db"));
        write(&root, FILE, "func main() {}\n");
        let store = Store::open_writer(&db).unwrap();
        let mut observed = Vec::new();
        let result = index_repo(&root, &store, &options(), &mut NoSearchSink, &mut |progress| {
            if progress.phase == IndexPhase::Parsing {
                let reader = Store::open_reader(&db).unwrap();
                observed.push(reader.metadata(INDEX_STATE_KEY).unwrap());
            }
        }, None).unwrap();
        assert!(result.success, "{result:?}");
        assert!(!observed.is_empty(), "Parsing progress was not reported");
        assert!(observed.iter().all(|value| value.as_deref() == Some("indexing")), "{observed:?}");
    });

    // Fork 4fdda779 src/index.ts:901,915-944.
    cases.check("rit_cancelled_build_stores_failed_without_framework_stamps", move || {
        let tree = temp_tree("status-build-cancelled");
        let (root, db) = (tree.root.join("repo"), tree.root.join("index.db"));
        write(&root, FILE, "import Vapor\nfunc main() {}\n");
        let store = Store::open_writer(&db).unwrap();
        let cancelled = AtomicBool::new(true);
        let result = index_repo(&root, &store, &options(), &mut NoSearchSink, &mut |_| {}, Some(&cancelled)).unwrap();
        assert!(!result.success && result.cancelled, "{result:?}");
        assert_eq!(row(&db, INDEX_STATE_KEY), Some(("failed".into(), 1_000)));
        for key in [FRAMEWORKS_AT_INDEX_KEY, FRAMEWORKS_SINCE_INDEX_KEY, RESOLVER_FRAMEWORKS_AT_INDEX_KEY] {
            assert_eq!(row(&db, key), None, "{key}");
        }
    });

    // Fork 4fdda779 src/index.ts:901,1043-1051.
    cases.check("rit_build_stamps_all_framework_keys", move || {
        let tree = temp_tree("status-build-frameworks");
        let (root, db) = (tree.root.join("repo"), tree.root.join("index.db"));
        write(&root, FILE, "import Vapor\nfunc main() {}\n");
        let _store = build(&root, &db);
        assert_eq!(row(&db, FRAMEWORKS_AT_INDEX_KEY), Some(("[\"vapor\"]".into(), 1_000)));
        assert_eq!(row(&db, RESOLVER_FRAMEWORKS_AT_INDEX_KEY), Some(("[\"vapor\"]".into(), 1_000)));
        assert_eq!(row(&db, FRAMEWORKS_SINCE_INDEX_KEY), Some(("".into(), 1_000)));
    });

    // Fork 4fdda779 src/index.ts:901,1043-1051.
    cases.check("rit_rebuild_clears_frameworks_since_index", move || {
        let tree = temp_tree("status-build-reset");
        let (root, db) = (tree.root.join("repo"), tree.root.join("index.db"));
        write(&root, FILE, "func main() {}\n");
        let store = build(&root, &db);
        store.set_metadata(FRAMEWORKS_SINCE_INDEX_KEY, "{\"added\":[\"vapor\"],\"removed\":[]}", 7).unwrap();
        let result = index_repo(&root, &store, &options(), &mut NoSearchSink, &mut |_| {}, None).unwrap();
        assert!(result.success, "{result:?}");
        assert_eq!(row(&db, FRAMEWORKS_SINCE_INDEX_KEY), Some(("".into(), 1_000)));
    });
}
