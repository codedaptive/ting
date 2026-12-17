// codechi:test rit
//! Store-backed coverage of the index and sync status writers.

use std::path::Path;
use std::sync::atomic::AtomicBool;

use ::index::{
    index_repo, read_index_status_facts, sync_paths, sync_repo, IndexOptions, IndexPhase, IndexState,
    NoSearchSink, FRAMEWORKS_AT_INDEX_KEY, FRAMEWORKS_SINCE_INDEX_KEY, INDEX_STATE_KEY,
    RESOLVER_FRAMEWORKS_AT_INDEX_KEY,
};
use ::store::Store;
use ::watcher::ChangeSet;

use crate::support::{temp_tree, write};

const FILE: &str = "Sources/App/main.swift";

fn options() -> IndexOptions<'static> {
    IndexOptions { indexed_at: Some(1_000), threads: 1, ..IndexOptions::default() }
}

fn build(root: &Path, db: &Path) -> Store {
    let store = Store::open_writer(db).unwrap();
    let result = index_repo(root, &store, &options(), &mut NoSearchSink, &mut |_| {}, None).unwrap();
    assert!(result.success, "{result:?}");
    store
}

fn row(db: &Path, key: &str) -> Option<(String, i64)> {
    let connection = rusqlite::Connection::open(db).unwrap();
    let mut statement = connection.prepare("SELECT value, updated_at FROM project_metadata WHERE key = ?1").unwrap();
    let mut rows = statement.query([key]).unwrap();
    rows.next().unwrap().map(|r| (r.get(0).unwrap(), r.get(1).unwrap()))
}

// Fork 4fdda779 src/index.ts:915-944.
#[test]
fn rit_clean_build_stores_complete_and_facts_read_complete() {
    let tree = temp_tree("status-build-complete");
    let (root, db) = (tree.root.join("repo"), tree.root.join("index.db"));
    write(&root, FILE, "func main() {}\n");
    let store = build(&root, &db);
    assert_eq!(row(&db, INDEX_STATE_KEY), Some(("complete".into(), 1_000)));
    assert_eq!(read_index_status_facts(&store, &root).unwrap().state, Some(IndexState::Complete));
}

// Fork 4fdda779 src/index.ts:709-713.
#[test]
fn rit_build_exposes_indexing_during_parsing() {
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
}

// Fork 4fdda779 src/index.ts:901,915-944.
#[test]
fn rit_cancelled_build_stores_failed_without_framework_stamps() {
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
}

// Fork 4fdda779 src/index.ts:901,1043-1051.
#[test]
fn rit_build_stamps_all_framework_keys() {
    let tree = temp_tree("status-build-frameworks");
    let (root, db) = (tree.root.join("repo"), tree.root.join("index.db"));
    write(&root, FILE, "import Vapor\nfunc main() {}\n");
    let _store = build(&root, &db);
    assert_eq!(row(&db, FRAMEWORKS_AT_INDEX_KEY), Some(("[\"vapor\"]".into(), 1_000)));
    assert_eq!(row(&db, RESOLVER_FRAMEWORKS_AT_INDEX_KEY), Some(("[\"vapor\"]".into(), 1_000)));
    assert_eq!(row(&db, FRAMEWORKS_SINCE_INDEX_KEY), Some(("".into(), 1_000)));
}

// Fork 4fdda779 src/index.ts:901,1043-1051.
#[test]
fn rit_rebuild_clears_frameworks_since_index() {
    let tree = temp_tree("status-build-reset");
    let (root, db) = (tree.root.join("repo"), tree.root.join("index.db"));
    write(&root, FILE, "func main() {}\n");
    let store = build(&root, &db);
    store.set_metadata(FRAMEWORKS_SINCE_INDEX_KEY, "{\"added\":[\"vapor\"],\"removed\":[]}", 7).unwrap();
    let result = index_repo(&root, &store, &options(), &mut NoSearchSink, &mut |_| {}, None).unwrap();
    assert!(result.success, "{result:?}");
    assert_eq!(row(&db, FRAMEWORKS_SINCE_INDEX_KEY), Some(("".into(), 1_000)));
}

// Fork 4fdda779 src/index.ts:1863-1868.
#[test]
fn rit_whole_tree_sync_closes_indexing_and_facts_read_complete() {
    let tree = temp_tree("status-sync-close");
    let (root, db) = (tree.root.join("repo"), tree.root.join("index.db"));
    write(&root, FILE, "func main() {}\n");
    let store = build(&root, &db);
    store.set_metadata(INDEX_STATE_KEY, "indexing", 7).unwrap();
    let result = sync_repo(&root, &store, &options(), &mut NoSearchSink, &mut |_| {}, None).unwrap();
    assert!(result.success, "{result:?}");
    assert_eq!(row(&db, INDEX_STATE_KEY), Some(("complete".into(), 1_000)));
    assert_eq!(read_index_status_facts(&store, &root).unwrap().state, Some(IndexState::Complete));
}

// Fork 4fdda779 src/index.ts:1863-1868.
#[test]
fn rit_named_path_sync_leaves_indexing() {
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
}

// Fork 4fdda779 src/index.ts:1863-1868.
#[test]
fn rit_whole_tree_sync_leaves_failed_and_partial() {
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
}

// Fork 4fdda779 src/index.ts:1863-1868 (successful recovery).
#[test]
fn rit_cancelled_whole_tree_sync_leaves_indexing() {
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
}

// Fork 4fdda779 src/index.ts:1065-1078,1250.
#[test]
fn rit_sync_stamps_detected_framework_change_and_facts_report_it() {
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
}

// Fork 4fdda779 src/index.ts:1065-1078,1250.
#[test]
fn rit_sync_extracting_nothing_leaves_framework_change_untouched() {
    let tree = temp_tree("status-sync-no-extraction");
    let (root, db) = (tree.root.join("repo"), tree.root.join("index.db"));
    write(&root, FILE, "func main() {}\n");
    let store = build(&root, &db);
    store.set_metadata(FRAMEWORKS_SINCE_INDEX_KEY, "{\"added\":[\"vapor\"],\"removed\":[]}", 7).unwrap();
    let result = sync_repo(&root, &store, &options(), &mut NoSearchSink, &mut |_| {}, None).unwrap();
    assert!(result.success, "{result:?}");
    assert!(result.added.is_empty() && result.modified.is_empty(), "{result:?}");
    assert_eq!(row(&db, FRAMEWORKS_SINCE_INDEX_KEY), Some(("{\"added\":[\"vapor\"],\"removed\":[]}".into(), 7)));
}
