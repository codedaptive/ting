// codechi:test zit
use std::collections::HashSet;
use std::sync::atomic::AtomicBool;

use ::index::engine::engine_test_support::{call, hand_store, node, remove_for_test};
use ::store::Store;

fn store_with_callers(name: &str) -> (::repo_state::git::test_dir::TestDir, Store) {
    let nodes = [node("a1", "a.rs", "a", 1), node("c1", "c.rs", "c", 1), node("b1", "b.rs", "helper", 1)];
    let edges = [call("a1", "b1", Some("helper")), call("c1", "b1", Some("helper"))];
    hand_store(name, &nodes, &edges)
}

#[test]
fn zit_a_removed_file_goes_with_its_resurrected_references_and_rewritten_callers_are_left_out() {
    let (dir, store) = store_with_callers("remove-files");
    let rewritten: HashSet<String> = ["b.rs".to_string(), "c.rs".to_string()].into();
    let result = remove_for_test(&dir, &store, vec!["b.rs".into()], &rewritten, None);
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
    let cancel = AtomicBool::new(true);
    let result = remove_for_test(&dir, &store, vec!["b.rs".into()], &HashSet::new(), Some(&cancel));
    assert!(result.removed.is_empty());
    assert_eq!(store.nodes_by_file("b.rs").unwrap().len(), 1);
}

#[test]
fn zit_removing_one_target_keeps_the_call_to_the_other_file() {
    let nodes = [node("a1", "a.rs", "a", 1), node("b1", "b.rs", "b", 1), node("c1", "c.rs", "c", 1)];
    let edges = [call("a1", "b1", Some("b")), call("a1", "c1", Some("c"))];
    let (dir, store) = hand_store("remove-stable-target", &nodes, &edges);
    let result = remove_for_test(&dir, &store, vec!["b.rs".into()], &HashSet::new(), None);
    assert_eq!(store.edges_out("a1", &[]).unwrap(), [call("a1", "c1", Some("c"))]);
    assert_eq!((result.nodes_removed, result.references_resurrected), (1, 1));
}
