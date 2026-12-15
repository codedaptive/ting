use index_build::engine_test_support::{built, put};
use index_engine::sync_paths;
use search_sink_fake::{RecordingSearchSink, SinkCall};
use index_types::IndexOptions;
use shared_model::FileRecord;
use store_handle::Store;
use graph_data::StoreBatch;
use watcher_bursts::ChangeSet;

fn wipe(store: &Store, path: &str) -> FileRecord {
    let before = store.file_by_path(path).unwrap().unwrap();
    store.delete_file_rows(path).unwrap();
    let wiped = FileRecord { node_count: 0, errors: None, ..before.clone() };
    store.write_batch(&StoreBatch { files: &[wiped], ..StoreBatch::default() }).unwrap();
    before
}

fn files() -> [(&'static str, &'static str); 2] {
    [("a.rs", "pub fn a() {}\n"), ("b.rs", "pub fn b() {}\n")]
}

#[test]
fn only_the_named_files_that_changed_are_extracted_again() {
    let (root, store) = built("sync-paths", &files());
    put(&root, "b.rs", "pub fn b() {}\npub fn b2() {}\n");
    put(&root, "c.rs", "pub fn c() {}\n");
    let changes = ChangeSet { changed: vec!["a.rs".into(), "b.rs".into()], ..ChangeSet::default() };
    let options = IndexOptions { indexed_at: Some(2), resolve_workers: Some(2), ..Default::default() };
    let mut sink = RecordingSearchSink::default();
    let result = sync_paths(&root, &store, &changes, &options, None, &mut sink, &mut |_| {}, None).unwrap();
    assert_eq!((result.files_checked, result.unchanged), (2, 1));
    assert_eq!(result.modified, ["b.rs"]);
    assert!(result.added.is_empty(), "c.rs was not named");
    assert_eq!(store.file_by_path("a.rs").unwrap().unwrap().indexed_at, 1, "no work for the unchanged file");
    assert_eq!(store.file_by_path("b.rs").unwrap().unwrap().indexed_at, 2);
    assert!(store.file_by_path("c.rs").unwrap().is_none());
    assert_eq!(sink.calls.len(), 4, "begin, replace b.rs, stamp, commit: {:?}", sink.calls);
}

#[test]
fn a_named_file_the_project_now_excludes_leaves_the_index() {
    let (root, store) = built("sync-paths-excluded", &files());
    let options = IndexOptions {
        scan: Some(::shared_model::ScanConfig {
            exclude: vec!["b.rs".into()],
            ..::shared_model::ScanConfig::default()
        }),
        resolve_workers: Some(2),
        ..Default::default()
    };
    let changes = ChangeSet { changed: vec!["b.rs".into()], ..ChangeSet::default() };
    let mut sink = RecordingSearchSink::default();
    let result = sync_paths(&root, &store, &changes, &options, None, &mut sink, &mut |_| {}, None).unwrap();
    assert_eq!(result.removed, ["b.rs"]);
    assert!(store.file_by_path("b.rs").unwrap().is_none());
    assert!(sink.calls.contains(&SinkCall::RemoveFile { path: "b.rs".into() }));
}

#[test]
fn only_a_full_rescan_repairs_a_wiped_row() {
    let (root, store) = built("sync-paths-no-heal", &files());
    let before = wipe(&store, "a.rs");
    let changes = ChangeSet { changed: vec!["a.rs".into()], ..ChangeSet::default() };
    let options = IndexOptions { resolve_workers: Some(2), ..Default::default() };
    let result =
        sync_paths(&root, &store, &changes, &options, None, &mut RecordingSearchSink::default(), &mut |_| {}, None)
            .unwrap();
    assert!(result.added.is_empty() && result.modified.is_empty(), "{result:?}");
    assert_eq!(store.file_by_path("a.rs").unwrap().unwrap().node_count, 0, "only a full reconcile heals");
    assert!(store.nodes_by_file("a.rs").unwrap().is_empty());

    let changes = ChangeSet { full_rescan: true, ..ChangeSet::default() };
    let result =
        sync_paths(&root, &store, &changes, &options, None, &mut RecordingSearchSink::default(), &mut |_| {}, None)
            .unwrap();
    assert_eq!(result.added, ["a.rs"], "{result:?}");
    assert_eq!(store.file_by_path("a.rs").unwrap().unwrap().node_count, before.node_count);
    assert!(!store.nodes_by_name("a").unwrap().is_empty());
}

#[test]
fn sync_segment_vocab_heals_before_writing_changed_file() {
    let (root, store) = built(
        "segment-vocab-before-writes",
        &[("a.rs", "pub fn alpha_one() {}\n"), ("b.rs", "pub fn beta_one() {}\n")],
    );
    assert!(!store.nodes_by_name("alpha_one").unwrap().is_empty());
    assert!(!store.nodes_by_name("beta_one").unwrap().is_empty());
    store.clear_name_segment_vocab().unwrap();
    assert!(store.is_name_segment_vocab_empty().unwrap());
    put(&root, "b.rs", "pub fn gamma_two() {}\n");
    let changes = ChangeSet { changed: vec!["b.rs".into()], ..ChangeSet::default() };
    let result = sync_paths(
        &root,
        &store,
        &changes,
        &IndexOptions { resolve_workers: Some(2), ..Default::default() },
        None,
        &mut RecordingSearchSink::default(),
        &mut |_| {},
        None,
    )
    .unwrap();
    assert_eq!(result.modified, ["b.rs"]);
    assert!(!store.nodes_by_name("gamma_two").unwrap().is_empty());
    assert!(!store.is_name_segment_vocab_empty().unwrap(), "changed node writes must populate the vocabulary");
    assert!(store.delete_file_rows("b.rs").unwrap() > 0);
    assert!(store.nodes_by_name("gamma_two").unwrap().is_empty());
    assert!(!store.nodes_by_name("alpha_one").unwrap().is_empty());
    store.prune_name_segment_vocab().unwrap();
    assert!(
        !store.is_name_segment_vocab_empty().unwrap(),
        "unchanged alpha_one must have been healed before gamma_two was written"
    );
}
