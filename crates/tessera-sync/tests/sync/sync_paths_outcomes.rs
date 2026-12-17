//! Named-path sync leaves file rows, nodes and edges unchanged and tells the sidecar nothing on cancellation (the
//! segment-vocabulary heal that `sync_paths` runs under its mark is not covered), treats sidecar failure as a warning,
//! and records failed paths alongside dirty paths while preserving the indexed commit during a partial sync.

use std::path::Path;
use std::sync::atomic::AtomicBool;

use ::index_build::engine_test_support::{built, put, snapshot};
use ::index_engine::sync_paths;
use ::index_types::IndexOptions;
use ::search_sink_fake::RecordingSearchSink;
use ::graph_data::status::INDEXED_AT_COMMIT_KEY;
use ::index_git::INDEXED_DIRTY_PATHS_KEY;
use vcs_fake::Repository;
use ::watcher_bursts::ChangeSet;

const A: &str = "pub fn a() {}\n";

fn changes(root: &Path) -> ChangeSet {
    std::fs::remove_file(root.join("a.rs")).unwrap();
    put(root, "new.rs", "pub fn n() {}\n");
    ChangeSet { added: vec!["new.rs".into()], removed: vec!["a.rs".into()], ..ChangeSet::default() }
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    cases.check("rit_a_sync_cancelled_before_it_starts_writes_nothing_and_tells_the_sidecar_nothing", move || {
        let (root, store) = built("paths-cancelled", &[("a.rs", A)]);
        let before = snapshot(&store);
        let changes = changes(&root);
        let cancel = AtomicBool::new(true);
        let options = IndexOptions { indexed_at: Some(2), ..IndexOptions::default() };
        let mut sink = RecordingSearchSink::default();
        let result = sync_paths(&root, &store, &changes, &options, None, &mut sink, &mut |_| {}, Some(&cancel)).unwrap();
        assert!(result.cancelled && !result.success);
        assert!(result.removed.is_empty());
        assert_eq!(result.added, ["new.rs"], "found, not written");
        assert_eq!(snapshot(&store), before);
        assert!(sink.calls.is_empty());
    });

    cases.check("rit_a_failing_sidecar_is_a_warning_and_the_sync_still_succeeds", move || {
        let (root, store) = built("paths-sink-fails", &[("a.rs", A)]);
        let changes = changes(&root);
        let options = IndexOptions { indexed_at: Some(2), ..IndexOptions::default() };
        let mut sink = RecordingSearchSink { failing: true, ..RecordingSearchSink::default() };
        let result = sync_paths(&root, &store, &changes, &options, None, &mut sink, &mut |_| {}, None).unwrap();
        assert!(result.success);
        assert_eq!((result.added.clone(), result.removed.clone()), (vec!["new.rs".to_string()], vec!["a.rs".to_string()]));
        assert_eq!(result.warnings.len(), 1, "{:?}", result.warnings);
        assert!(store.file_by_path("a.rs").unwrap().is_none() && store.file_by_path("new.rs").unwrap().is_some());
    });

    cases.check("rit_with_git_a_partial_sync_keeps_the_stamp_and_records_its_paths_and_failures", move || {
        let (root, store) = built("paths-git", &[("a.rs", A)]);
        store.set_metadata(INDEXED_AT_COMMIT_KEY, "c1", 1).unwrap();
        store.set_metadata(INDEXED_DIRTY_PATHS_KEY, r#"{"commit":"c1","paths":[]}"#, 1).unwrap();
        std::fs::create_dir_all(root.join("dir.rs")).unwrap();
        let git = Repository::default();
        ccvcslib::Vcs::make_repository(&git, &root).unwrap();
        git.apply(&root, vcs_steps::Step::Write("new.rs", "pub fn n() {}")).unwrap();
        let options = IndexOptions { git: Some(&git), indexed_at: Some(2), ..IndexOptions::default() };
        let mut changes = changes(&root);
        changes.added.push("dir.rs".into());
        let result = sync_paths(&root, &store, &changes, &options, None, &mut RecordingSearchSink::default(), &mut |_| {}, None).unwrap();
        assert_eq!(result.failed, ["dir.rs"]);
        assert_eq!(store.metadata(INDEXED_AT_COMMIT_KEY).unwrap().as_deref(), Some("c1"));
        assert_eq!(store.metadata(INDEXED_DIRTY_PATHS_KEY).unwrap().as_deref(), Some(r#"{"commit":"c1","paths":["dir.rs","new.rs"]}"#));
    });
}
