//! The build stamp in a real store: a full index that succeeds with at least one file writes `indexed_with_version`
//! and `indexed_with_extraction_version`, stamped with the build's `indexed_at` (the fork's src/index.ts:903-907 at
//! 4fdda779), through `index_repo`, `build_project_index` and the builder's cold build; a cancelled build, a build of
//! no files and a sync write neither. The stored rows are read with plain SQLite, beside the store's own `metadata`
//! read.

use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use ::index_project::build_project_index;
use ::index_build::index_repo;
use ::index_engine::sync_repo;
use ::index_types::IndexOptions;
use ::index_search::NoSearchSink;
use ::index_git::{INDEXED_WITH_EXTRACTION_VERSION_KEY, INDEXED_WITH_VERSION_KEY};
use ::store_location::database_path;
use ::store_handle::Store;
use serde_json::json;

use crate::builder_service_support::in_process;
use crate::support::{temp_tree, write};

/// The workspace's package version, which every crate shares (`version.workspace = true`).
const VERSION: &str = env!("CARGO_PKG_VERSION");
/// `EXTRACTION_VERSION` (extract-base extraction_version.rs) written out, as the stamp's unit test has it: a bump
/// turns both red on purpose.
const EXTRACTION_VERSION: &str = "28";

const KEYS: [&str; 2] = [INDEXED_WITH_VERSION_KEY, INDEXED_WITH_EXTRACTION_VERSION_KEY];

fn one_file(root: &Path) {
    write(root, "src/a.rs", "pub fn a() {}\n");
}

/// The `project_metadata` row of `key` in the store at `db`: its value and `updated_at`.
fn row(db: &Path, key: &str) -> Option<(String, i64)> {
    let connection = rusqlite::Connection::open(db).unwrap();
    let mut statement = connection.prepare("SELECT value, updated_at FROM project_metadata WHERE key = ?1").unwrap();
    let mut rows = statement.query([key]).unwrap();
    rows.next().unwrap().map(|r| (r.get(0).unwrap(), r.get(1).unwrap()))
}

/// Both stamp keys as the store reads them.
fn stamp(db: &Path) -> [Option<String>; 2] {
    let store = Store::open_reader(db).unwrap();
    KEYS.map(|key| store.metadata(key).unwrap())
}

fn stamped() -> [Option<String>; 2] {
    [Some(VERSION.to_string()), Some(EXTRACTION_VERSION.to_string())]
}

fn index_at(root: &Path, db: &Path, indexed_at: i64, cancel: Option<&AtomicBool>) -> ::index_types::IndexResult {
    let store = Store::open_writer(db).unwrap();
    let options = IndexOptions { indexed_at: Some(indexed_at), threads: 1, ..IndexOptions::default() };
    let result = index_repo(root, &store, &options, &mut NoSearchSink, &mut |_| {}, cancel).unwrap();
    store.close().unwrap();
    result
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    cases.check("rit_index_repo_writes_both_keys_stamped_with_its_indexed_at", move || {
        let tree = temp_tree("stamp-index-repo");
        let (root, db) = (tree.root.join("repo"), tree.root.join("index.db"));
        one_file(&root);
        let result = index_at(&root, &db, 4_242, None);
        assert!(result.success && result.files_indexed == 1, "{result:?}");
        assert_eq!(stamp(&db), stamped());
        assert_eq!(row(&db, INDEXED_WITH_VERSION_KEY), Some((VERSION.to_string(), 4_242)));
        assert_eq!(row(&db, INDEXED_WITH_EXTRACTION_VERSION_KEY), Some((EXTRACTION_VERSION.to_string(), 4_242)));
    });

    cases.check("rit_a_cancelled_build_and_a_build_of_no_files_write_neither_key", move || {
        let tree = temp_tree("stamp-none");
        let (root, db) = (tree.root.join("repo"), tree.root.join("cancelled.db"));
        one_file(&root);
        let cancelled = index_at(&root, &db, 1_000, Some(&AtomicBool::new(true)));
        assert!(!cancelled.success, "{cancelled:?}");
        assert_eq!(stamp(&db), [None, None], "cancelled");

        let (empty, empty_db) = (tree.root.join("empty"), tree.root.join("empty.db"));
        write(&empty, "README", "no source here\n");
        let nothing = index_at(&empty, &empty_db, 1_000, None);
        assert!(nothing.success && nothing.files_indexed == 0, "{nothing:?}");
        assert_eq!(stamp(&empty_db), [None, None], "no file indexed");
    });

    cases.check("rit_build_project_index_writes_both_keys", move || {
        let tree = temp_tree("stamp-project");
        let root = tree.root.join("repo");
        one_file(&root);
        let db = database_path(&root);
        let options = IndexOptions { indexed_at: Some(5_000), threads: 1, ..IndexOptions::default() };
        let result = build_project_index(&root, &db, &options, Duration::from_secs(30), &mut |_| {}, None).unwrap();
        assert!(result.success, "{result:?}");
        assert_eq!(stamp(&db), stamped());
        assert_eq!(row(&db, INDEXED_WITH_VERSION_KEY).map(|(_, at)| at), Some(5_000));
    });

    cases.check("rit_the_builders_cold_build_writes_both_keys", move || {
        let tree = temp_tree("stamp-builder");
        let root = tree.root.join("repo");
        one_file(&root);
        let key = root.to_string_lossy().into_owned();
        let (mut wire, jobs, serving) = in_process(&tree.root.join("state"));
        assert_eq!(wire.request("ensure", json!({ "projectPath": key }))["result"]["kind"], "building");
        assert!(jobs.wait_ended_ok("cold-build", &key), "the cold build ran: {:?}", jobs.all());
        wire.close();
        serving.join().unwrap();
        assert_eq!(stamp(&database_path(&root)), stamped());
    });

    cases.check("rit_a_sync_after_a_build_leaves_seeded_stamp_values_as_they_were", move || {
        let tree = temp_tree("stamp-sync");
        let (root, db) = (tree.root.join("repo"), tree.root.join("index.db"));
        one_file(&root);
        index_at(&root, &db, 1_000, None);
        let store = Store::open_writer(&db).unwrap();
        for key in KEYS {
            store.set_metadata(key, "seeded", 7).unwrap();
        }
        write(&root, "src/a.rs", "pub fn a() {}\npub fn b() {}\n");
        write(&root, "src/c.rs", "pub fn c() {}\n");
        let options = IndexOptions { indexed_at: Some(9_000), threads: 1, ..IndexOptions::default() };
        let synced = sync_repo(&root, &store, &options, &mut NoSearchSink, &mut |_| {}, None).unwrap();
        store.close().unwrap();
        assert!(synced.success && synced.added == ["src/c.rs"] && synced.modified == ["src/a.rs"], "{synced:?}");
        for key in KEYS {
            assert_eq!(row(&db, key), Some(("seeded".to_string(), 7)), "{key}");
        }
    });
}
