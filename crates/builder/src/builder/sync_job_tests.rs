// codechi:test rit
use std::sync::Arc;

use super::builder_test_support::{has_node, idle_shared, indexed_repo, node_id, search_ids, write, OtherProcess};
use super::hold::Hold;
use super::hold_phase::HoldPhase;
use super::sync_job::sync_job;
use ::host_lock::writer::REBUILD_LOCK_FILE;
use ::store::location::database_path;
use ::store::Store;
use crate::JobKind;
use crate::QueuedJob;
use ::watch_sync::WatchSyncError;
use ::search::search::corpus::search_sidecar_path;
use super::builder_test_support::default_key;

fn job(kind: JobKind, root: &str, paths: &[&str]) -> QueuedJob {
    let paths = paths.iter().map(|p| p.to_string()).collect();
    QueuedJob { id: "x".into(), kind, root: root.into(), folder: None, paths, also_roots: vec![], attempt: 0, not_before_ms: 0 }
}

/// `root` indexed and held writable by `shared`, as an open job leaves it (no watcher).
fn held(name: &str) -> (::repo_state::git::test_dir::TestDir, Arc<super::service_shared::ServiceShared>, String) {
    let root = indexed_repo(&format!("{name}-repo"));
    let (shared, _) = idle_shared(name);
    let key = root.to_string_lossy().into_owned();
    let mut hold = Hold::opening(1);
    hold.phase = HoldPhase::Held;
    hold.owner = true;
    hold.store = Some(Arc::new(Store::open_writer(&database_path(&root)).unwrap()));
    shared.lock().holds.insert(default_key(&key), hold);
    (root, shared, key)
}

#[test]
fn rit_a_watch_sync_syncs_the_paths_it_names_and_a_sync_the_whole_tree() {
    let (root, shared, key) = held("sync-job");
    write(&root, "src/a.rs", "pub fn a() {}\npub fn a2() {}\n");
    write(&root, "src/b.rs", "pub fn b() {}\n");
    let named = sync_job(&shared, &job(JobKind::WatchSync, &key, &["src/a.rs"])).unwrap();
    assert_eq!((named.modified.clone(), named.added.clone()), (vec!["src/a.rs".to_string()], vec![]));
    assert!(has_node(&root, "src/a.rs", "a2"));
    let whole = sync_job(&shared, &job(JobKind::Sync, &key, &[])).unwrap();
    assert_eq!(whole.added, ["src/b.rs"]);
}

#[test]
fn rit_a_hold_opens_its_sidecar_on_its_first_sync_keeps_it_and_tells_it_each_batch() {
    let (root, shared, key) = held("sync-job-search");
    assert_eq!(search_ids(&root, "a"), None, "the index was built with no sidecar");
    write(&root, "src/b.rs", "pub fn bravo() {}\n");
    let first = sync_job(&shared, &job(JobKind::Sync, &key, &[])).unwrap();
    assert_eq!(first.warnings, Vec::<String>::new());
    assert!(shared.lock().holds[&default_key(&key)].search.is_some(), "the hold keeps its writer");
    assert!(search_ids(&root, "a").unwrap().contains(&node_id(&root, "src/a.rs", "a")), "rebuilt on open");
    assert_eq!(search_ids(&root, "bravo"), Some(vec![node_id(&root, "src/b.rs", "bravo")]));

    write(&root, "src/a.rs", "pub fn alpha() {}\n");
    std::fs::remove_file(root.join("src/b.rs")).unwrap();
    let second = sync_job(&shared, &job(JobKind::Sync, &key, &[])).unwrap();
    assert_eq!(second.warnings, Vec::<String>::new());
    assert_eq!(search_ids(&root, "alpha"), Some(vec![node_id(&root, "src/a.rs", "alpha")]));
    assert_eq!(search_ids(&root, "bravo"), Some(vec![]), "the deleted file's nodes are gone");
}

#[test]
fn rit_a_sync_that_fails_discards_the_sidecar_so_the_next_open_rebuilds_it() {
    let (root, shared, key) = held("sync-job-search-failed");
    // The hold's index opened for reading: the sidecar opens and is rebuilt from it, then the sync's first write fails.
    shared.lock().holds.get_mut(&default_key(&key)).unwrap().store = Some(Arc::new(Store::open_reader(&database_path(&root)).unwrap()));
    write(&root, "src/b.rs", "pub fn bravo() {}\n");
    assert!(sync_job(&shared, &job(JobKind::Sync, &key, &[])).is_err());
    assert!(shared.lock().holds[&default_key(&key)].search.is_none());
    assert!(!search_sidecar_path(&database_path(&root)).exists(), "discarded, not kept behind the store");
}

#[test]
fn rit_a_sidecar_that_cannot_open_leaves_the_sync_done_with_a_warning() {
    let (root, shared, key) = held("sync-job-search-blocked");
    // A folder where the sidecar file should be: SQLite cannot open it.
    std::fs::create_dir_all(search_sidecar_path(&database_path(&root))).unwrap();
    write(&root, "src/b.rs", "pub fn bravo() {}\n");
    let result = sync_job(&shared, &job(JobKind::Sync, &key, &[])).unwrap();
    assert_eq!(result.added, ["src/b.rs"]);
    assert!(!result.warnings.is_empty(), "{:?}", result.warnings);
    assert!(result.warnings.iter().all(|warning| warning.starts_with("search sidecar:")), "{:?}", result.warnings);
    assert!(shared.lock().holds[&default_key(&key)].search.is_none());
    assert!(has_node(&root, "src/b.rs", "bravo"));
}

#[test]
fn rit_scan_config_catch_up_sync_skips_what_the_root_config_excludes() {
    let (root, shared, key) = held("scan-config-catch-up");
    write(&root, "ccting.json", r#"{"exclude":["src/skip.rs"]}"#);
    write(&root, "src/skip.rs", "pub fn skip() {}\n");
    sync_job(&shared, &job(JobKind::CatchUp, &key, &[])).unwrap();
    assert!(!has_node(&root, "src/skip.rs", "skip"), "the catch-up sync follows the root's exclude");
}

#[test]
fn rit_a_sync_whose_delta_passes_its_bound_compacts_the_sidecar() {
    let (root, shared, key) = held("sync-job-compact");
    // More functions than the writer's floor for a compaction (1000 rows outside the base), in one new file.
    let body: String = (0..1_001).map(|i| format!("pub fn many{i}() {{}}\n")).collect();
    write(&root, "src/many.rs", &body);
    let result = sync_job(&shared, &job(JobKind::Sync, &key, &[])).unwrap();
    assert_eq!(result.warnings, Vec::<String>::new());
    let state = shared.lock();
    let writer = state.holds[&default_key(&key)].search.as_ref().expect("the hold keeps its writer");
    assert!(!writer.needs_compact().unwrap(), "the sync's delta was folded into a new base");
    drop(state);
    assert_eq!(search_ids(&root, "many500"), Some(vec![node_id(&root, "src/many.rs", "many500")]));
}

mod integration {
    use super::*;

    #[test]
    fn rit_a_released_hold_refuses_and_a_rebuild_in_progress_is_contention() {
        let (root, shared, key) = held("sync-job-refused");
        let other = OtherProcess::start();
        other.holds(&root, REBUILD_LOCK_FILE);
        let busy = sync_job(&shared, &job(JobKind::CatchUp, &key, &[]));
        assert!(matches!(busy, Err(WatchSyncError::LockUnavailable(_))), "{busy:?}");
        shared.lock().holds.get_mut(&default_key(&key)).unwrap().closed = true;
        assert_eq!(
            sync_job(&shared, &job(JobKind::Sync, &key, &[])),
            Err(WatchSyncError::Failed(format!("{key} was released by the index builder")))
        );
    }

    #[test]
    fn rit_scan_config_sync_and_partial_watch_sync_agree_with_the_default_builder_watcher() {
        for kind in [JobKind::Sync, JobKind::WatchSync] {
            let (root, shared, key) = held("scan-config-sync-kinds");
            write(&root, "ccting.json", r#"{"exclude":["src/a.rs","gen/"]}"#);
            write(&root, "gen/skip.rs", "pub fn skip() {}\n");
            write(&root, "src/keep.rs", "pub fn keep() {}\n");
            write(&root, "src/later.rs", "pub fn later() {}\n");
            let options = (shared.options.watch_options)();
            assert!(options.watch.scan_config.is_none());
            let watch = ::watcher::FileWatcher::start(&root, options.watch, |_| {}).unwrap();
            let scope = watch.scope().unwrap();
            assert!(scope.ignores("src/a.rs") && scope.ignores("gen/skip.rs"));
            assert!(!scope.ignores("src/keep.rs"));
            let result = sync_job(
                &shared,
                &job(kind, &key, &["src/a.rs", "gen/skip.rs", "src/keep.rs"]),
            )
            .unwrap();
            assert!(result.success, "{kind:?}: {result:?}");
            assert_eq!(result.removed, ["src/a.rs"], "{kind:?}: {result:?}");
            assert!(!has_node(&root, "gen/skip.rs", "skip"));
            assert!(has_node(&root, "src/keep.rs", "keep"));
            assert_eq!(has_node(&root, "src/later.rs", "later"), kind == JobKind::Sync);
            if kind == JobKind::WatchSync {
                assert_eq!(result.files_checked, 3, "the watch job stays partial");
            }
        }
    }
}
