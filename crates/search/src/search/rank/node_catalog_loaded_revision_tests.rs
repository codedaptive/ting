// codechi:test rit
use super::rank_fixture::{node, RankIndex};
use super::NodeCatalog;

#[test]
fn rit_loaded_revision_tracks_the_last_refresh() {
    let index = RankIndex::new("loaded-revision", &[node("a", "alpha", "a.rs")], false);
    let mut catalog = NodeCatalog::default();
    assert_eq!(catalog.loaded_revision(), None);

    catalog.refresh(&index.store).unwrap();
    assert_eq!(catalog.loaded_revision(), Some(index.store.revision().unwrap()));
}
