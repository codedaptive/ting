//! Build small test projects and compare the rows stored for them.

use crate::index_repo;
use ::repo_state::git::temp_dir;
use ::repo_state::git::test_dir::TestDir;
use ::store::Store;
use index_search::NoSearchSink;
use index_types::IndexOptions;
use std::path::Path;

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

/// A temporary project cold-built with `indexed_at` 1 and its references resolved. Returns the project root and the store.
pub fn built(name: &str, files: &[(&str, &str)]) -> (TestDir, Store) {
    let dir = temp_dir(name);
    let root = dir.join("project");
    for (rel, body) in files {
        put(&root, rel, body);
    }
    let store = Store::open_writer(&dir.join("index.db")).unwrap();
    let options = IndexOptions { indexed_at: Some(1), threads: 2, resolve_workers: Some(2), ..IndexOptions::default() };
    index_repo(&root, &store, &options, &mut NoSearchSink, &mut |_| {}, None).unwrap();
    (dir.subdir("project"), store)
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
