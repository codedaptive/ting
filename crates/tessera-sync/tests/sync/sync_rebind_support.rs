//! Helpers for the sync-rebind fixtures (`sync_rebind.rs`): a TypeScript repository in a temp tree, indexed and
//! synced into one store, and the ground truth a sync must reach, a cold build of the same tree into a second store.
//! Edges are compared as whole sets of `source|target|kind` lines, never as counts: the fork's convergence suite
//! (fork 4fdda779, `__tests__/sync-rebuild-convergence.test.ts:18-20`) found the drift runs in both directions and
//! nets out of a total.

use std::collections::BTreeSet;
use std::path::PathBuf;

use ::index_build::index_repo;
use ::index_engine::sync_repo;
use ::index_types::IndexOptions;
use ::index_search::NoSearchSink;
use ::store_handle::Store;

use crate::support::{temp_tree, TempTree};

/// A repository under `tree.root/repo` and its synced store at `tree.root/index.db`.
pub struct Rebind {
    pub tree: TempTree,
    pub root: PathBuf,
    pub store: Store,
}

fn options() -> IndexOptions<'static> {
    IndexOptions { indexed_at: Some(1_000), ..IndexOptions::default() }
}

/// Writes `files` under a fresh repository and cold-builds it into the store the fixture then syncs.
pub fn indexed(name: &str, files: &[(&str, &str)]) -> Rebind {
    let tree = temp_tree(name);
    let root = tree.root.join("repo");
    for (path, body) in files {
        crate::support::write(&root, path, body);
    }
    let store = Store::open_writer(&tree.root.join("index.db")).unwrap();
    let built = index_repo(&root, &store, &options(), &mut NoSearchSink, &mut |_| {}, None).unwrap();
    assert!(built.success, "{built:?}");
    Rebind { tree, root, store }
}

impl Rebind {
    pub fn write(&self, path: &str, body: &str) {
        crate::support::write(&self.root, path, body);
    }

    pub fn remove(&self, path: &str) {
        std::fs::remove_file(self.root.join(path)).unwrap();
    }

    /// One whole-tree sync, as a watcher's or a `git pull`'s batch arrives.
    pub fn sync(&self) {
        sync_repo(&self.root, &self.store, &options(), &mut NoSearchSink, &mut |_| {}, None).unwrap();
    }

    /// The edge set of a cold build of the tree as it is now, in a store of its own.
    pub fn rebuilt(&self, name: &str) -> BTreeSet<String> {
        let store = Store::open_writer(&self.tree.root.join(format!("{name}.db"))).unwrap();
        let built = index_repo(&self.root, &store, &options(), &mut NoSearchSink, &mut |_| {}, None).unwrap();
        assert!(built.success, "{built:?}");
        edge_set(&store)
    }

    /// Asserts the synced store's edges equal a cold build's, naming each edge on either side.
    pub fn assert_converged(&self) {
        let synced = edge_set(&self.store);
        assert!(!synced.is_empty(), "the fixture produced no edges at all");
        let rebuilt = self.rebuilt("rebuilt");
        let missing: Vec<_> = rebuilt.difference(&synced).collect();
        let stale: Vec<_> = synced.difference(&rebuilt).collect();
        assert!(missing.is_empty() && stale.is_empty(), "missing from synced: {missing:#?}\nstale in synced: {stale:#?}");
    }

    /// For each `calls` edge into a node named `callee`, the file that node is in, sorted.
    pub fn call_targets(&self, callee: &str) -> Vec<String> {
        call_targets(&self.store, callee)
    }

    /// `call_targets` of a cold build of the tree as it is now, in a store of its own: the answer a sync must reach.
    pub fn rebuilt_call_targets(&self, name: &str, callee: &str) -> Vec<String> {
        let store = Store::open_writer(&self.tree.root.join(format!("{name}.db"))).unwrap();
        let built = index_repo(&self.root, &store, &options(), &mut NoSearchSink, &mut |_| {}, None).unwrap();
        assert!(built.success, "{built:?}");
        call_targets(&store, callee)
    }
}

fn call_targets(store: &Store, callee: &str) -> Vec<String> {
    let targets = store.nodes_by_name(callee).unwrap();
    let ids: Vec<&str> = targets.iter().map(|n| n.id.as_str()).collect();
    let mut files: Vec<String> = Vec::new();
    for edge in store.edges_into(&ids, &[::shared_model::EdgeKind::Calls]).unwrap() {
        let target = targets.iter().find(|n| n.id == edge.target).unwrap();
        files.push(target.file_path.clone());
    }
    files.sort();
    files
}

/// Every edge in `store` as `source|target|kind`.
pub fn edge_set(store: &Store) -> BTreeSet<String> {
    let mut edges = BTreeSet::new();
    for file in store.all_files().unwrap() {
        let nodes = store.nodes_by_file(&file.path).unwrap();
        let ids: Vec<&str> = nodes.iter().map(|n| n.id.as_str()).collect();
        for edge in store.edges_out_of(&ids, &[]).unwrap() {
            edges.insert(format!("{}|{}|{:?}", edge.source, edge.target, edge.kind));
        }
    }
    edges
}
