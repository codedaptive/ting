//! Fixtures for the engine unit tests and the sync integration tests: hand-made nodes and edges, and a small
//! project cold-built into a store.

#[cfg(test)]
use std::fs::{File, FileTimes};
use std::path::Path;
#[cfg(test)]
use std::time::{Duration, UNIX_EPOCH};

use ::shared::Edge;
use ::shared::EdgeKind;
#[cfg(test)]
use ::shared::FileRecord;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use ::store::Store;
use ::store::StoreBatch;
use ::repo_state::git::temp_dir;
use ::repo_state::git::test_dir::TestDir;
use crate::index_repo;
use crate::new_index_result;
use crate::IndexOptions;
use crate::NoSearchSink;
use crate::SyncResult;

pub fn node(id: &str, file: &str, name: &str, line: u32) -> Node {
    Node {
        id: id.into(),
        kind: NodeKind::Function,
        name: name.into(),
        qualified_name: name.into(),
        file_path: file.into(),
        language: Language::Rust,
        start_line: line,
        end_line: line,
        start_column: 0,
        end_column: 1,
        docstring: None,
        signature: None,
        visibility: None,
        is_exported: None,
        is_async: None,
        is_static: None,
        is_abstract: None,
        decorators: None,
        type_parameters: None,
        return_type: None,
        updated_at: 0,
    }
}

pub fn call(source: &str, target: &str, ref_name: Option<&str>) -> Edge {
    let metadata = ref_name.map(|name| {
        let mut map = serde_json::Map::new();
        map.insert("refName".into(), name.into());
        map.insert("refKind".into(), "calls".into());
        map
    });
    Edge {
        source: source.into(),
        target: target.into(),
        kind: EdgeKind::Calls,
        metadata,
        line: Some(1),
        column: Some(0),
        provenance: None,
    }
}

pub fn hand_store(name: &str, nodes: &[Node], edges: &[Edge]) -> (TestDir, Store) {
    let dir = temp_dir(name);
    let store = Store::open_writer(&dir.join("index.db")).unwrap();
    store.write_batch(&StoreBatch { nodes, edges, ..StoreBatch::default() }).unwrap();
    store.finish_index_job(&StoreBatch::default(), &[], 1).unwrap();
    (dir, store)
}

/// Writes `body` to `root`/`rel`, creating its folders; an empty `body` deletes the file.
pub fn put(root: &Path, rel: &str, body: &str) {
    let path = root.join(rel);
    if body.is_empty() {
        std::fs::remove_file(path).unwrap();
        return;
    }
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, body).unwrap();
}

/// Sets the modification time of `root`/`rel` to `ms` milliseconds since the epoch, its bytes untouched.
#[cfg(test)]
pub(super) fn set_mtime(root: &Path, rel: &str, ms: i64) {
    let file = File::options().write(true).open(root.join(rel)).unwrap();
    let at = UNIX_EPOCH + Duration::from_millis(u64::try_from(ms).unwrap());
    file.set_times(FileTimes::new().set_modified(at)).unwrap();
}

/// Moves the modification time of `root`/`rel` one hour past its current one, so a rewrite that kept the size
/// never carries the mtime its record holds, however soon after the build it landed.
#[cfg(test)]
pub(super) fn later(root: &Path, rel: &str) {
    let modified = std::fs::metadata(root.join(rel)).unwrap().modified().unwrap();
    let ms = modified.duration_since(UNIX_EPOCH).unwrap().as_millis() as i64;
    set_mtime(root, rel, ms + 3_600_000);
}

/// Wipes `path` as an interrupted extraction's write could: its nodes and every row hanging off them gone, its
/// record written back with `node_count` 0, no errors, and the same content hash and stat. Returns the record
/// before the wipe.
#[cfg(test)]
pub(super) fn wipe(store: &Store, path: &str) -> FileRecord {
    let before = store.file_by_path(path).unwrap().unwrap();
    store.delete_file_rows(path).unwrap();
    let wiped = FileRecord { node_count: 0, errors: None, ..before.clone() };
    store.write_batch(&StoreBatch { files: &[wiped], ..StoreBatch::default() }).unwrap();
    before
}

#[cfg(test)]
pub(super) fn with_hash(store: &Store, path: &str, hash: &str) {
    let record = store.file_by_path(path).unwrap().unwrap();
    let rewritten = FileRecord { content_hash: hash.into(), indexed_at: record.modified_at + 5_000, ..record };
    store.write_batch(&StoreBatch { files: &[rewritten], ..StoreBatch::default() }).unwrap();
}

/// A temp project (outside git, so discovery walks it) with `files`, cold-built into a store beside it with
/// `indexed_at` 1 and its references resolved. Returns the project root and the store.
pub fn built(name: &str, files: &[(&str, &str)]) -> (TestDir, Store) {
    let dir = temp_dir(name);
    let root = dir.join("project");
    for (rel, body) in files {
        put(&root, rel, body);
    }
    let store = Store::open_writer(&dir.join("index.db")).unwrap();
    let options = IndexOptions { indexed_at: Some(1), threads: 2, ..IndexOptions::default() };
    index_repo(&root, &store, &options, &mut NoSearchSink, &mut |_| {}, None).unwrap();
    (dir.subdir("project"), store)
}

pub fn empty_sync_result(files: usize) -> SyncResult {
    SyncResult {
        success: false,
        cancelled: false,
        files_checked: 0,
        added: Vec::new(),
        modified: Vec::new(),
        removed: Vec::new(),
        unchanged: 0,
        failed: Vec::new(),
        not_read: Vec::new(),
        nodes_removed: 0,
        edges_reattached: 0,
        references_resurrected: 0,
        extraction: new_index_result(files, 0.0),
        warnings: Vec::new(),
    }
}

/// Every file record, node and edge `store` holds, as sorted lines, for comparing two stores.
pub fn snapshot(store: &Store) -> Vec<String> {
    let mut rows = Vec::new();
    for file in store.all_files().unwrap() {
        rows.push(format!("{file:?}"));
        let nodes = store.nodes_by_file(&file.path).unwrap();
        let ids: Vec<&str> = nodes.iter().map(|n| n.id.as_str()).collect();
        rows.extend(store.edges_out_of(&ids, &[]).unwrap().iter().map(|e| format!("{e:?}")));
        rows.extend(nodes.iter().map(|n| format!("{n:?}")));
    }
    rows.sort();
    rows
}

#[cfg(feature = "test-support")]
pub fn remove_for_test(
    root: &Path,
    store: &Store,
    paths: Vec<String>,
    rewritten: &std::collections::HashSet<String>,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> SyncResult {
    let options = IndexOptions::default();
    let run = super::sync_run::SyncRun {
        root,
        store,
        options: &options,
        indexed_at: 5,
        cancel,
        started: std::time::Instant::now(),
    };
    let edits = super::edit_scope::EditScope::new(store, rewritten).unwrap();
    let mut result = empty_sync_result(0);
    super::remove_files::remove_files(&run, paths, &edits, &mut result, &mut false).unwrap();
    result
}
