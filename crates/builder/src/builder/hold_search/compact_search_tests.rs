// codechi:test rit
use ::repo_state::git::test_dir::TestDir;

use super::super::builder_test_support::{indexed_repo, node_id, search_ids};
use ::index::project_index::compact_search;
use ::shared::Node;
use ::store::location::database_path;
use ::store::Store;
use ::index::is_sink_warning;
use ::index::store_nodes;
use ::search::search::corpus::SearchWriter;

/// `count` nodes named `ghost` in `src/ghost.rs`, none of them in the store: copies of `like` with their own ids.
fn ghosts(like: &Node, count: usize) -> Vec<Node> {
    (0..count)
        .map(|i| Node {
            id: format!("ghost#{i}"),
            name: "ghost".into(),
            qualified_name: format!("src/ghost.rs::ghost{i}"),
            file_path: "src/ghost.rs".into(),
            ..like.clone()
        })
        .collect()
}

/// An indexed repository's store, and its sidecar's writer rebuilt from the store and then given one committed batch
/// of `ghost_count` nodes the store does not hold: that many rows outside the base.
fn synced(name: &str, ghost_count: usize) -> (TestDir, Store, SearchWriter) {
    let root = indexed_repo(name);
    let db = database_path(&root);
    let store = Store::open_writer(&db).unwrap();
    let nodes = store_nodes(&store).unwrap();
    let mut writer = SearchWriter::open(&db).unwrap();
    writer.rebuild(&nodes).unwrap();
    writer.begin().unwrap();
    writer.replace_file("src/ghost.rs", &ghosts(&nodes[0], ghost_count)).unwrap();
    writer.commit().unwrap();
    (root, store, writer)
}

#[test]
fn rit_a_delta_past_its_bound_is_folded_into_a_base_rebuilt_from_the_store() {
    let (root, store, mut writer) = synced("compact-search-due", 1_001);
    assert!(writer.needs_compact().unwrap());
    assert_eq!(compact_search(&store, &mut writer), None);
    assert!(!writer.needs_compact().unwrap());
    // Stamped again after the rebuild that cleared the stamp, so the startup check can still tell it fell behind.
    assert_eq!(writer.stamped().unwrap(), Some(store.content_revision().unwrap()));
    assert_eq!(search_ids(&root, "ghost"), Some(vec![]), "the store holds no ghost");
    assert!(search_ids(&root, "a").unwrap().contains(&node_id(&root, "src/a.rs", "a")), "the store's nodes stay");
}

#[test]
fn rit_a_delta_within_its_bound_is_left_as_it_is() {
    let (root, store, mut writer) = synced("compact-search-within", 10);
    assert!(!writer.needs_compact().unwrap());
    assert_eq!(compact_search(&store, &mut writer), None);
    assert_eq!(search_ids(&root, "ghost").unwrap().len(), 10, "not compacted");
}

#[test]
fn rit_a_refused_compaction_is_a_sidecar_warning() {
    let (_root, store, mut writer) = synced("compact-search-refused", 1_001);
    // Inside an open batch the writer refuses to compact.
    writer.begin().unwrap();
    let warning = compact_search(&store, &mut writer).unwrap();
    assert!(warning.starts_with("search sidecar: compact failed"), "{warning}");
    assert!(is_sink_warning(&warning));
}
