// codechi:test rit
use std::collections::HashSet;
use std::sync::atomic::AtomicBool;
use std::time::Instant;

use super::engine_test_support::{call, empty_sync_result, hand_store, node};
use super::remove_files::remove_files;
use super::sync_run::SyncRun;
use ::store::Store;
use crate::IndexOptions;

fn store_with_callers(name: &str) -> (::repo_state::git::test_dir::TestDir, Store) {
    let nodes = [node("a1", "a.rs", "a", 1), node("c1", "c.rs", "c", 1), node("b1", "b.rs", "helper", 1)];
    let edges = [call("a1", "b1", Some("helper")), call("c1", "b1", Some("helper"))];
    hand_store(name, &nodes, &edges)
}

#[test]
fn rit_a_removed_file_goes_with_its_resurrected_references_and_rewritten_callers_are_left_out() {
    let (dir, store) = store_with_callers("remove-files");
    let options = IndexOptions::default();
    let run =
        SyncRun { root: &dir, store: &store, options: &options, indexed_at: 5, cancel: None, started: Instant::now() };
    let rewritten: HashSet<String> = ["b.rs".to_string(), "c.rs".to_string()].into();
    let mut result = empty_sync_result(0);
    remove_files(&run, vec!["b.rs".into()], &rewritten, &mut result, &mut false).unwrap();
    assert_eq!(result.removed, ["b.rs"]);
    assert_eq!((result.nodes_removed, result.references_resurrected), (1, 1));
    assert!(store.nodes_by_file("b.rs").unwrap().is_empty());
    let pending = store.pending_references_after(0, 10, None).unwrap();
    let from: Vec<&str> = pending.iter().map(|r| r.from_node_id.as_str()).collect();
    assert_eq!(from, ["a1"], "c.rs is rewritten by this sync, so its edge is not resurrected");
    assert_eq!(store.counts().unwrap().edges, 0);
}

#[test]
fn a_cancelled_run_removes_nothing() {
    let (dir, store) = store_with_callers("remove-files-cancelled");
    let options = IndexOptions::default();
    let cancel = AtomicBool::new(true);
    let run = SyncRun {
        root: &dir,
        store: &store,
        options: &options,
        indexed_at: 5,
        cancel: Some(&cancel),
        started: Instant::now(),
    };
    let mut result = empty_sync_result(0);
    remove_files(&run, vec!["b.rs".into()], &HashSet::new(), &mut result, &mut false).unwrap();
    assert!(result.removed.is_empty());
    assert_eq!(store.nodes_by_file("b.rs").unwrap().len(), 1);
}
