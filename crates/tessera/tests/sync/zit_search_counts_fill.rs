// codechi:test zit

use std::sync::atomic::{AtomicBool, Ordering};

use ::builder::seed::{is_finished_index, seed_from_sibling};
use ::index::{index_repo, sync_repo, IndexOptions, IndexPhase};
use ::search::search::corpus::{SearchReader, SearchWriter};
use ::shared::{Language, Node, NodeKind};
use ::store::{location::database_path, IndexCompletion, Store, StoreBatch, StoreError};

use crate::support::{git, temp_tree, write};

#[test]
fn zit_cold_build_fills_search_counts_before_stamping_sidecar() {
    let tree = temp_tree("search-counts-cold");
    let root = tree.root.join("repo");
    write(&root, "src/a.rs", "pub fn alpha() {}\n");
    write(&root, "src/b.rs", "pub fn bravo() {}\n");
    let db = database_path(&root);
    let store = Store::open_writer(&db).unwrap();
    let mut search = SearchWriter::open(&db).unwrap();
    let result = store.with_cold_build(|store| {
        index_repo(&root, store, &IndexOptions::default(), &mut search, &mut |_| {}, None)
    }).unwrap();
    assert!(result.success && result.warnings.is_empty(), "{result:?}");
    assert_eq!(store.completion().unwrap(), IndexCompletion::Complete);
    let totals = store.search_totals(&[]);
    assert!(totals.is_ok(), "finished build has unreadable search counts: {totals:?}");
    let totals = totals.unwrap();
    assert_eq!(totals.documents, u64::try_from(store.counts().unwrap().nodes).unwrap());
    assert!(totals.tokens > 0);
    assert!(SearchReader::open(&db).unwrap().unwrap().is_current(&store).unwrap());
}

fn pending_store(db: &std::path::Path) -> (Store, Node) {
    let store = Store::open_writer(db).unwrap();
    let node = Node {
        id: "fixture".into(), kind: NodeKind::Function, name: "fixture".into(),
        qualified_name: "file.rs::fixture".into(), file_path: "file.rs".into(),
        language: Language::Rust, start_line: 1, end_line: 1, start_column: 0, end_column: 19,
        docstring: None, signature: None, visibility: None, is_exported: None, is_async: None,
        is_static: None, is_abstract: None, decorators: None, type_parameters: None,
        return_type: None, updated_at: 1,
    };
    store.finish_index_job(&StoreBatch { nodes: std::slice::from_ref(&node), ..Default::default() }, &[], 1).unwrap();
    assert!(matches!(store.search_totals(&[]), Err(StoreError::Unreadable { .. })));
    (store, node)
}

#[test]
fn zit_in_place_index_over_pending_counts_fills_them() {
    let tree = temp_tree("search-counts-pending-build");
    let root = tree.root.join("repo");
    write(&root, "file.rs", "pub fn fixture() {}\n");
    let db = database_path(&root);
    let (store, _) = pending_store(&db);
    store.close().unwrap();
    assert!(is_finished_index(&root, None));

    let store = Store::open_writer(&db).unwrap();
    let mut search = SearchWriter::open(&db).unwrap();
    let result = index_repo(&root, &store, &IndexOptions::default(), &mut search, &mut |_| {}, None).unwrap();
    assert!(result.success, "{result:?}");
    let totals = store.search_totals(&[]);
    assert!(totals.is_ok(), "finished build has unreadable search counts: {totals:?}");
    let totals = totals.unwrap();
    assert_eq!(totals.documents, u64::try_from(store.counts().unwrap().nodes).unwrap());
    assert!(totals.tokens > 0);
    assert!(SearchReader::open(&db).unwrap().unwrap().is_current(&store).unwrap());
}

#[test]
fn zit_resumed_sync_fills_counts_of_cut_short_build() {
    let tree = temp_tree("search-counts-resumed-sync");
    let root = tree.root.join("repo");
    write(&root, "src/a.rs", "pub fn alpha() {}\n");
    write(&root, "src/b.rs", "pub fn bravo() {}\n");
    let db = database_path(&root);
    let store = Store::open_writer(&db).unwrap();
    let mut search = SearchWriter::open(&db).unwrap();
    let options = IndexOptions { threads: 1, window: 1, files_per_batch: 1, ..Default::default() };
    let cancel = AtomicBool::new(false);
    let result = store.with_cold_build(|store| {
        index_repo(&root, store, &options, &mut search, &mut |progress| {
            if progress.phase == IndexPhase::Parsing && progress.current == 1 {
                cancel.store(true, Ordering::SeqCst);
            }
        }, Some(&cancel))
    }).unwrap();
    assert!(result.cancelled && !result.success, "{result:?}");
    assert_eq!(store.own_completion().unwrap(), IndexCompletion::Incomplete);
    assert!(matches!(store.search_totals(&[]), Err(StoreError::Unreadable { .. })));

    let result = sync_repo(&root, &store, &options, &mut search, &mut |_| {}, None).unwrap();
    assert!(result.success && !result.cancelled && result.warnings.is_empty(), "{result:?}");
    assert_eq!(store.own_completion().unwrap(), IndexCompletion::Complete);
    let totals = store.search_totals(&[]).unwrap();
    assert_eq!(totals.documents, u64::try_from(store.counts().unwrap().nodes).unwrap());
    assert!(totals.tokens > 0);
    assert!(SearchReader::open(&db).unwrap().unwrap().is_current(&store).unwrap());
}

#[test]
fn zit_seed_fills_pending_sibling_counts_and_restamps_sidecar() {
    let tree = temp_tree("search-counts-seed");
    let source = tree.root.join("source");
    let target = tree.root.join("target");
    write(&source, "file.rs", "pub fn fixture() {}\n");
    git(&source, &["init", "-q"]);
    git(&source, &["add", "."]);
    git(&source, &["commit", "-q", "-m", "fixture"]);
    git(&source, &["worktree", "add", "-q", "--detach", "../target"]);
    let db = database_path(&source);
    let (store, node) = pending_store(&db);
    let mut search = SearchWriter::open(&db).unwrap();
    search.rebuild(&[node]).unwrap();
    search.stamp_content_revision(store.content_revision().unwrap()).unwrap();
    drop(search);
    assert!(matches!(store.search_totals(&[]), Err(StoreError::Unreadable { .. })));
    assert!(SearchReader::open(&db).unwrap().unwrap().is_current(&store).unwrap());
    store.close().unwrap();
    assert!(is_finished_index(&source, None));

    seed_from_sibling(&target, &source, None, None).unwrap();
    let target_db = database_path(&target);
    let seeded = Store::open_reader(&target_db).unwrap();
    let totals = seeded.search_totals(&[]);
    assert!(totals.is_ok(), "seed has unreadable search counts: {totals:?}");
    let totals = totals.unwrap();
    assert_eq!(totals.documents, 1);
    assert!(totals.tokens > 0);
    assert!(SearchReader::open(&target_db).unwrap().unwrap().is_current(&seeded).unwrap());
}
