//! The sync engine end to end: a small multi-language repository cold-built into a store, then edited, added to
//! and deleted from on disk, and synced, whole-tree and by named paths. The synced store is compared row by row
//! (files, nodes, edges, references, the pending count) with a cold build of the final tree, after a sync writing
//! several files per transaction, two of them calling each other; the search sidecar's calls, and every step of a
//! sync, are checked against a reader that sees only committed rows.

use std::path::Path;

use ::shared_model::Node;
use ::store_handle::Store;
use ::index_build::index_repo;
use ::index_engine::sync_paths;
use ::index_engine::sync_repo;
use ::watcher_bursts::ChangeSet;
use ::index_types::IndexOptions;
use index_data::IndexProgress;
use ::index_search::NoSearchSink;
use ::search_sink_fake::RecordingSearchSink;
use ::search_sink_api::SearchSink;
use ::search_sink_fake::SinkCall;
use ::graph_data::status::INDEXED_AT_COMMIT_KEY;
use ::index_git::INDEXED_DIRTY_PATHS_KEY;

use ccvcslib::GitVcs;
use crate::support::{git, snapshot, temp_tree, write};

/// Rust (a call across two files), TypeScript, Swift, Python and yaml.
fn repository(root: &Path) {
    write(root, "src/greet.rs", "pub fn greet() {\n    helper();\n}\n");
    write(root, "src/helper.rs", "pub fn helper() {}\n");
    write(root, "web/app.ts", "export function render(): void {}\n");
    write(root, "Sources/App/Model.swift", "class Model {\n    func load() {}\n}\n");
    write(root, "config/settings.yaml", "server:\n  port: 8080\n");
}

/// Edit the TypeScript file, add a Python one, delete the Swift one.
fn change(root: &Path) {
    write(root, "web/app.ts", "export function render(): void {}\nexport class Widget {}\n");
    write(root, "tools/run.py", "def run():\n    return 1\n");
    std::fs::remove_file(root.join("Sources/App/Model.swift")).unwrap();
}

/// Edit both Rust files so each calls into the other, every node moved down a line: the old `greet` to `helper`
/// edge is from a node this sync deletes, in the same batch as its target's file.
fn change_callers(root: &Path) {
    write(root, "src/greet.rs", "// edited\npub fn greet() {\n    helper();\n}\n\npub fn wave() {}\n");
    write(root, "src/helper.rs", "// edited\npub fn helper() {\n    wave();\n}\n");
}

fn options() -> IndexOptions<'static> {
    IndexOptions { indexed_at: Some(1_000), threads: 2, ..IndexOptions::default() }
}

/// `options` writing four files per transaction, so the edited files share one replace.
fn batched() -> IndexOptions<'static> {
    IndexOptions { files_per_batch: 4, ..options() }
}

fn build(root: &Path, db: &Path) -> Store {
    let store = Store::open_writer(db).unwrap();
    let result = index_repo(root, &store, &options(), &mut NoSearchSink, &mut |_| {}, None).unwrap();
    assert!(result.success, "{result:?}");
    store
}

/// Records the calls, and at `begin` what a separate reader of the index sees: only committed rows.
struct CommittedView {
    calls: RecordingSearchSink,
    reader: Store,
    seen_at_begin: Option<Vec<(String, String)>>,
}

impl SearchSink for CommittedView {
    fn rebuild(&mut self, nodes: &[Node]) -> Result<(), String> {
        self.calls.rebuild(nodes)
    }
    fn begin(&mut self) -> Result<(), String> {
        self.seen_at_begin = Some(self.reader.file_hashes().unwrap());
        self.calls.begin()
    }
    fn replace_file(&mut self, path: &str, nodes: &[Node]) -> Result<(), String> {
        self.calls.replace_file(path, nodes)
    }
    fn remove_file(&mut self, path: &str) -> Result<(), String> {
        self.calls.remove_file(path)
    }
    fn commit(&mut self) -> Result<(), String> {
        self.calls.commit()
    }
    fn discard(&mut self, db_path: &Path) -> Result<(), String> {
        self.calls.discard(db_path)
    }
    fn stamp(&mut self, revision: u64) -> Result<(), String> {
        self.calls.stamp(revision)
    }
}

#[test]
fn rit_a_reader_never_sees_a_replaced_file_absent() {
    let tree = temp_tree("sync-engine-committed");
    let root = tree.root.join("repo");
    repository(&root);
    let db = tree.root.join("index.db");
    let store = build(&root, &db);
    change(&root);
    change_callers(&root);
    let reader = Store::open_reader(&db).unwrap();
    let replaced = ["src/greet.rs", "src/helper.rs", "web/app.ts"];
    let mut absent = Vec::new();
    // Every progress call runs between the sync's transactions: the reader sees only what they committed.
    let mut look = |p: &IndexProgress| {
        let seen = reader.file_hashes().unwrap();
        let missing = replaced.iter().filter(|path| !seen.iter().any(|(s, _)| s == *path));
        absent.extend(missing.map(|path| format!("{path} at {:?} {}", p.phase, p.current)));
    };
    let result = sync_repo(&root, &store, &batched(), &mut NoSearchSink, &mut look, None).unwrap();
    assert!(result.success, "{result:?}");
    assert!(absent.is_empty(), "a reader saw a file absent mid-replace: {absent:?}");
}

mod edits;

pub(crate) fn cases(cases: &mut crate::Cases) {
    edits::cases(cases);
}

#[test]
fn committed_view_contract() {
    let tree = temp_tree("committed-view-contract");
    let db = tree.root.join("index.db");
    let mut sink = CommittedView {
        calls: RecordingSearchSink::default(),
        reader: Store::open_writer(&db).unwrap(),
        seen_at_begin: None,
    };
    search_sink_api::contracts::check(&mut sink, &db, false, false, &mut || {});
    assert_eq!(sink.seen_at_begin, Some(vec![]));
}
