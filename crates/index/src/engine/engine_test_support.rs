//! Fixtures for the engine unit tests and the sync integration tests: hand-made nodes and edges, and a small
//! project cold-built into a store.

use std::path::Path;

#[cfg(test)]
use ::shared::Edge;
#[cfg(test)]
use ::shared::EdgeKind;
#[cfg(test)]
use ::shared::Language;
#[cfg(test)]
use ::shared::Node;
#[cfg(test)]
use ::shared::NodeKind;
use ::store::Store;
use ::repo_state::git::temp_dir;
use ::repo_state::git::test_dir::TestDir;
use crate::index_repo;
use crate::IndexOptions;
use crate::NoSearchSink;

/// A Rust function node `name` in `file` at `line`, its id `id`.
#[cfg(test)]
pub(super) fn node(id: &str, file: &str, name: &str, line: u32) -> Node {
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

/// A `calls` edge from `source` to `target` at line 1, stamped with `ref_name` when given, as resolution stamps
/// the edges it makes.
#[cfg(test)]
pub(super) fn call(source: &str, target: &str, ref_name: Option<&str>) -> Edge {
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
