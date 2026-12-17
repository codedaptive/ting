//! The full reconcile's heal end to end: a small Python project cold-built into a store, one file's row wiped (its
//! nodes gone, its record left with no nodes, no errors and the content hash still matching disk), another file
//! edited, then a whole-tree sync. The synced store is compared row by row with a cold build of the final tree.
//! Also the segment-vocabulary heal under the sync's incomplete mark, named and whole-tree (server spec rule 56).

use std::path::Path;
use std::sync::atomic::AtomicBool;

use ::shared_model::{EdgeKind, FileRecord, Node, ReferenceKind, UnresolvedReference};
use ::graph_data::{IndexCompletion, StoreBatch};
use ::store_handle::Store;
use ::index_build::index_repo;
use ::index_engine::sync_repo;
use ::index_types::IndexOptions;
use ::index_search::NoSearchSink;

use crate::support::{temp_tree, write};

/// Two callers importing from one module. Nothing calls into `main.py`, so wiping it removes no other file's edge
/// that only re-extracting that other file would bring back.
fn project(root: &Path) {
    write(root, "util.py", "def helper():\n    return 1\n\n\ndef other():\n    return 2\n");
    write(root, "main.py", "from util import helper\n\n\ndef run():\n    return helper()\n");
    write(root, "extra.py", "from util import other\n\n\ndef go():\n    return other()\n");
}

fn options() -> IndexOptions<'static> {
    IndexOptions { indexed_at: Some(1_000), threads: 2, ..IndexOptions::default() }
}

fn build(root: &Path, db: &Path) -> Store {
    let store = Store::open_writer(db).unwrap();
    let result = index_repo(root, &store, &options(), &mut NoSearchSink, &mut |_| {}, None).unwrap();
    assert!(result.success, "{result:?}");
    store
}

/// The wipe an interrupted extraction's write leaves: the file's rows deleted, its record written back with no
/// nodes and no errors, same content hash and stat.
fn wipe(store: &Store, path: &str) {
    let before = store.file_by_path(path).unwrap().unwrap();
    store.delete_file_rows(path).unwrap();
    let wiped = FileRecord { node_count: 0, errors: None, ..before };
    store.write_batch(&StoreBatch { files: &[wiped], ..StoreBatch::default() }).unwrap();
}

/// Every file record (its `modified_at` and `indexed_at` left out), node (its `updated_at` zeroed), edge and
/// reference (its database row id left out), as sorted lines, and the pending-reference count.
fn snapshot(store: &Store) -> Vec<String> {
    let kinds: Vec<ReferenceKind> =
        EdgeKind::ALL.iter().map(|kind| ReferenceKind::Edge(*kind)).chain([ReferenceKind::FunctionRef]).collect();
    let mut rows = Vec::new();
    for file in store.all_files().unwrap() {
        rows.push(format!(
            "file {} {} {:?} size {} nodes {} errors {:?} generated {:?}",
            file.path, file.content_hash, file.language, file.size, file.node_count, file.errors, file.generated
        ));
        let nodes = store.nodes_by_file(&file.path).unwrap();
        let ids: Vec<&str> = nodes.iter().map(|n| n.id.as_str()).collect();
        rows.extend(store.edges_out_of(&ids, &[]).unwrap().iter().map(|e| format!("edge {e:?}")));
        let references = store.references_from_nodes(&ids, &kinds).unwrap();
        rows.extend(references.into_iter().map(|r| format!("reference {:?}", UnresolvedReference { row_id: None, ..r })));
        rows.extend(nodes.into_iter().map(|n| format!("node {:?}", Node { updated_at: 0, ..n })));
    }
    rows.push(format!("pending references: {}", store.counts().unwrap().pending_references));
    rows.sort();
    rows
}

// Each row gets its own project and is reported even if an earlier row fails.
fn vocab_heal_cases(named: bool, cases: &[(&str, bool, bool, bool, bool, Option<u64>, bool, IndexCompletion)]) {
    let mut failed = Vec::new();
    for &(name, clear, no_symbols, job_step, cancelled, count_delta, empty, completion) in cases {
        let outcome = std::panic::catch_unwind(|| {
            let tree = temp_tree(name);
            let root = tree.root.join("repo");
            if no_symbols {
                write(&root, "main.py", "import os\n");
            } else {
                project(&root);
            }
            let store = build(&root, &tree.root.join("index.db"));
            assert_eq!(store.completion().unwrap(), IndexCompletion::Complete, "{name}: initial completion");
            if no_symbols {
                let nodes = store.nodes_by_file("main.py").unwrap();
                assert!(!nodes.is_empty(), "{name}: fixture must have nodes");
                assert!(nodes.iter().all(|n| matches!(n.kind, ::shared_model::NodeKind::File | ::shared_model::NodeKind::Import)), "{name}: fixture must have no segmentable names: {nodes:?}");
            } else {
                assert!(!store.is_name_segment_vocab_empty().unwrap(), "{name}: initial vocab");
            }
            if clear {
                store.clear_name_segment_vocab().unwrap();
                assert!(store.is_name_segment_vocab_empty().unwrap(), "{name}: cleared vocab");
            }
            let before = store.write_count().unwrap();
            let opts = IndexOptions { job_step, ..options() };
            let cancel = AtomicBool::new(cancelled);
            let result = if named {
                let changes = ::watcher_bursts::ChangeSet { changed: vec!["main.py".into()], ..Default::default() };
                ::index_engine::sync_paths(&root, &store, &changes, &opts, None, &mut NoSearchSink, &mut |_| {}, Some(&cancel)).unwrap()
            } else {
                sync_repo(&root, &store, &opts, &mut NoSearchSink, &mut |_| {}, None).unwrap()
            };
            assert_eq!(result.cancelled, cancelled, "{name}: cancelled");
            assert_eq!(store.is_name_segment_vocab_empty().unwrap(), empty, "{name}: vocab empty");
            assert_eq!(store.completion().unwrap(), completion, "{name}: completion");
            if let Some(delta) = count_delta {
                assert_eq!(store.write_count().unwrap(), before + delta, "{name}: finished jobs");
            }
        });
        eprintln!("{name}: {}", if outcome.is_ok() { "PASS" } else { "FAIL" });
        if outcome.is_err() { failed.push(name); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

mod repairs;

pub(crate) fn cases(cases: &mut crate::Cases) {
    repairs::cases(cases);
}
