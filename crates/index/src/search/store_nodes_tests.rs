// codechi:test rit
use super::search_test_support::store_with;
use super::store_nodes::store_nodes;

#[test]
fn rit_every_node_comes_back_file_by_file_in_path_order() {
    let files = [("b.rs", "pub fn b() {}\n"), ("a.rs", "pub fn a() {}\npub fn c() {}\n")];
    let (_dir, store) = store_with("store-nodes", &files);
    let mut expected: Vec<String> = Vec::new();
    for path in ["a.rs", "b.rs"] {
        expected.extend(store.nodes_by_file(path).unwrap().into_iter().map(|n| n.id));
    }
    assert!(expected.len() >= 3, "{expected:?}");
    let ids: Vec<String> = store_nodes(&store).unwrap().into_iter().map(|n| n.id).collect();
    assert_eq!(ids, expected);
}

#[test]
fn rit_an_empty_store_has_none() {
    let (_dir, store) = store_with("store-nodes-empty", &[]);
    assert!(store_nodes(&store).unwrap().is_empty());
}
