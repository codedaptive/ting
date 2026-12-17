// codechi:test rit
//! The sync engine end to end: a small multi-language repository cold-built into a store, then edited, added to
//! and deleted from on disk, and synced, whole-tree and by named paths. The synced store is compared row by row
//! (files, nodes, edges, references, the pending count) with a cold build of the final tree, after a sync writing
//! several files per transaction, two of them calling each other; the search sidecar's calls, and every step of a
//! sync, are checked against a reader that sees only committed rows.

use std::path::Path;

use ::shared::Node;
use ::store::Store;
use ::index::index_repo;
use ::index::sync_paths;
use ::index::sync_repo;
use ::watcher::ChangeSet;
use ::index::IndexOptions;
use ::index::IndexProgress;
use ::index::NoSearchSink;
use ::index::RecordingSearchSink;
use ::search::SearchSink;
use ::index::SinkCall;
use ::index::INDEXED_AT_COMMIT_KEY;
use ::index::INDEXED_DIRTY_PATHS_KEY;

use ::repo_state::GitVcs;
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
fn rit_an_edit_an_add_and_a_delete_sync_to_what_a_cold_build_of_the_final_tree_stores() {
    let tree = temp_tree("sync-engine");
    let root = tree.root.join("repo");
    repository(&root);
    let db = tree.root.join("index.db");
    let store = build(&root, &db);
    change(&root);
    change_callers(&root);
    let reader = Store::open_reader(&db).unwrap();
    let mut sink = CommittedView { calls: RecordingSearchSink::default(), reader, seen_at_begin: None };
    let result = sync_repo(&root, &store, &batched(), &mut sink, &mut |_| {}, None).unwrap();

    assert!(result.success && result.warnings.is_empty(), "{result:?}");
    assert_eq!(result.added, ["tools/run.py"]);
    assert_eq!(result.modified, ["src/greet.rs", "src/helper.rs", "web/app.ts"]);
    assert_eq!(result.removed, ["Sources/App/Model.swift"]);
    assert_eq!(result.unchanged, 1);
    let cold = build(&root, &tree.root.join("cold.db"));
    assert_eq!(snapshot(&store), snapshot(&cold));

    let ids = |path: &str| store.nodes_by_file(path).unwrap().into_iter().map(|n| n.id).collect::<Vec<_>>();
    let replaced = ["tools/run.py", "src/greet.rs", "src/helper.rs", "web/app.ts"];
    let mut expected = vec![SinkCall::Begin];
    expected.extend(replaced.iter().map(|path| SinkCall::ReplaceFile { path: (*path).into(), node_ids: ids(path) }));
    expected.extend([
        SinkCall::RemoveFile { path: "Sources/App/Model.swift".into() },
        SinkCall::Stamp { revision: store.content_revision().unwrap() },
        SinkCall::Commit,
    ]);
    assert_eq!(sink.calls.calls, expected);
    assert_eq!(sink.seen_at_begin, Some(cold.file_hashes().unwrap()), "the batch starts after the store's commits");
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

#[test]
fn rit_named_paths_sync_only_what_changed_and_an_unchanged_one_costs_no_work() {
    let tree = temp_tree("sync-engine-paths");
    let root = tree.root.join("repo");
    repository(&root);
    let store = build(&root, &tree.root.join("index.db"));
    let helper_before = store.nodes_by_file("src/helper.rs").unwrap();
    change(&root);
    let changes = ChangeSet {
        added: vec!["tools/run.py".into()],
        changed: vec!["web/app.ts".into(), "src/helper.rs".into()],
        removed: vec!["Sources/App/Model.swift".into()],
        full_rescan: false,
    };
    let later = IndexOptions { indexed_at: Some(2_000), ..options() };
    let mut sink = RecordingSearchSink::default();
    let result = sync_paths(&root, &store, &changes, &later, None, &mut sink, &mut |_| {}, None).unwrap();

    assert!(result.success, "{result:?}");
    assert_eq!((result.files_checked, result.unchanged), (4, 1));
    assert_eq!((result.added.len(), result.modified.len(), result.removed.len()), (1, 1, 1));
    assert_eq!(result.extraction.files_discovered, 2, "only the added and the edited file are extracted");
    assert_eq!(store.file_by_path("src/helper.rs").unwrap().unwrap().indexed_at, 1_000);
    assert_eq!(store.nodes_by_file("src/helper.rs").unwrap(), helper_before);
    assert!(!sink.calls.iter().any(|c| matches!(c, SinkCall::ReplaceFile { path, .. } if path == "src/helper.rs")));
    assert_eq!(store.file_by_path("web/app.ts").unwrap().unwrap().indexed_at, 2_000);
}

#[test]
fn rit_in_a_git_repository_a_whole_tree_sync_stamps_head_and_keeps_the_uncommitted_paths() {
    let tree = temp_tree("sync-engine-git");
    let root = tree.root.join("repo");
    repository(&root);
    git(&root, &["init", "-q"]);
    git(&root, &["add", "."]);
    git(&root, &["commit", "-q", "-m", "first"]);
    let head = git(&root, &["rev-parse", "HEAD"]);
    let store = build(&root, &tree.root.join("index.db"));
    change(&root);
    let vcs = GitVcs::default();
    let options = IndexOptions { git: Some(&vcs), ..options() };
    let result = sync_repo(&root, &store, &options, &mut NoSearchSink, &mut |_| {}, None).unwrap();
    assert!(result.success, "{result:?}");
    assert_eq!(store.metadata(INDEXED_AT_COMMIT_KEY).unwrap(), Some(head.clone()));
    let expected = format!(r#"{{"commit":"{head}","paths":["Sources/App/Model.swift","tools/run.py","web/app.ts"]}}"#);
    assert_eq!(store.metadata(INDEXED_DIRTY_PATHS_KEY).unwrap(), Some(expected));
}
