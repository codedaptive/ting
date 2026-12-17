use index_build::{
    engine_test_support::{built, put, snapshot},
    index_repo,
};
use index_engine::sync_repo;
use index_search::NoSearchSink;
use search_sink_fake::{RecordingSearchSink, SinkCall};
use index_types::{IndexOptions, ResolutionOutcome};
use shared::test_support::TempDir;
use std::fs::{File, FileTimes};
use std::path::Path;
use std::time::{Duration, UNIX_EPOCH};
use store_handle::Store;

fn set_mtime(root: &Path, rel: &str, ms: i64) {
    let file = File::options().write(true).open(root.join(rel)).unwrap();
    let at = UNIX_EPOCH + Duration::from_millis(u64::try_from(ms).unwrap());
    file.set_times(FileTimes::new().set_modified(at)).unwrap();
}

fn later(root: &Path, rel: &str) {
    let modified = std::fs::metadata(root.join(rel)).unwrap().modified().unwrap();
    let ms = modified.duration_since(UNIX_EPOCH).unwrap().as_millis() as i64;
    set_mtime(root, rel, ms + 3_600_000);
}

// A grouped use emits the two full bindings and one generic `crate` reference.
const A: &str = "use crate::{helper, other};\n\npub fn a() {\n    helper();\n    other();\n}\n";
const LIB: &str = "mod a;\nmod b;\nmod c;\npub use crate::{b::helper, c::other};\n";
const MOVED_LIB: &str = "mod a;\nmod b;\nmod d;\npub use crate::{b::helper, d::other};\n";

/// `a.rs` calls the crate's re-exported `helper` and `other`. Updating the root's re-export when `c.rs` moves to
/// `d.rs` keeps the caller unchanged and its imports valid, so the sync still tests reattachment and resurrection.
const FILES: [(&str, &str); 4] =
    [("a.rs", A), ("b.rs", "pub fn helper() {}\n"), ("c.rs", "pub fn other() {}\n"), ("lib.rs", LIB)];

/// A cold build of `root` as it is now, resolved, every row stamped `indexed_at` 1.
fn cold(root: &std::path::Path) -> (::shared::test_support::TempDir, Store) {
    let dir = TempDir::new("sync-repo-cold");
    let store = Store::open_writer(&dir.join("index.db")).unwrap();
    let options = IndexOptions { indexed_at: Some(1), resolve_workers: Some(2), ..Default::default() };
    index_repo(root, &store, &options, &mut NoSearchSink, &mut |_| {}, None).unwrap();
    (dir, store)
}

#[test]
fn an_edit_an_add_and_a_delete_leave_the_store_a_cold_build_would_and_one_sidecar_batch() {
    let (root, store) = built("sync-repo", &FILES);
    put(&root, "b.rs", "// moved\n\npub fn helper() {}\n");
    put(&root, "c.rs", "");
    put(&root, "d.rs", "pub fn other() {}\n");
    put(&root, "lib.rs", MOVED_LIB);
    later(&root, "lib.rs"); // MOVED_LIB is LIB's size, so only the mtime tells the rewrite apart unread
    let options = IndexOptions { indexed_at: Some(1), resolve_workers: Some(2), ..Default::default() };
    let mut sink = RecordingSearchSink::default();
    let result = sync_repo(&root, &store, &options, &mut sink, &mut |_| {}, None).unwrap();
    assert!(result.success, "{result:?}");
    assert_eq!(
        (result.added.clone(), result.modified.clone(), result.removed.clone()),
        (vec!["d.rs".to_string()], vec!["b.rs".to_string(), "lib.rs".to_string()], vec!["c.rs".to_string()])
    );
    assert_eq!((result.files_checked, result.unchanged), (4, 1));
    assert!(matches!(result.extraction.resolution, ResolutionOutcome::Ran(_)));
    let (_cold_dir, cold_store) = cold(&root);
    assert_eq!(snapshot(&store), snapshot(&cold_store));
    let ids = |path: &str| store.nodes_by_file(path).unwrap().into_iter().map(|n| n.id).collect::<Vec<_>>();
    assert_eq!(
        sink.calls,
        vec![
            SinkCall::Begin,
            SinkCall::ReplaceFile { path: "d.rs".into(), node_ids: ids("d.rs") },
            SinkCall::ReplaceFile { path: "b.rs".into(), node_ids: ids("b.rs") },
            SinkCall::ReplaceFile { path: "lib.rs".into(), node_ids: ids("lib.rs") },
            SinkCall::RemoveFile { path: "c.rs".into() },
            SinkCall::Stamp { revision: store.content_revision().unwrap() },
            SinkCall::Commit,
        ]
    );
}

#[test]
fn unchanged_content_only_needs_a_search_stamp_when_its_stat_changes() {
    let (root, store) = built("sync-repo-unchanged", &[("a.rs", "pub fn a() {}\n")]);
    let mut sink = RecordingSearchSink::default();
    let writes = store.write_count().unwrap();
    let options = IndexOptions { indexed_at: Some(9), resolve_workers: Some(2), ..Default::default() };
    let result = sync_repo(&root, &store, &options, &mut sink, &mut |_| {}, None).unwrap();
    assert_eq!((result.unchanged, result.extraction.files_discovered), (1, 0));
    assert!(sink.calls.is_empty());
    assert_eq!(store.write_count().unwrap(), writes);
    assert_eq!(store.file_by_path("a.rs").unwrap().unwrap().indexed_at, 1);

    let old = store.file_by_path("a.rs").unwrap().unwrap();
    set_mtime(&root, "a.rs", old.modified_at + 3_600_000);
    let before = store.revision().unwrap();
    let content = store.content_revision().unwrap();
    let mut sink = RecordingSearchSink { stamp: Some(before), ..RecordingSearchSink::default() };
    let result = sync_repo(&root, &store, &options, &mut sink, &mut |_| {}, None).unwrap();
    assert!(result.success && result.added.is_empty() && result.modified.is_empty(), "{result:?}");
    // The refresh set the mark and moved the store's revision, but a stat refresh moves no content revision; with
    // no file written or removed, the sidecar still gets an empty batch stamped at the content revision.
    assert!(store.revision().unwrap() > before, "the stat refresh committed a write");
    assert_eq!(store.content_revision().unwrap(), content, "a stat refresh is not content");
    assert_eq!(sink.calls, vec![SinkCall::Begin, SinkCall::Stamp { revision: content }, SinkCall::Commit]);
    assert_eq!(sink.stamp, Some(content));
}
