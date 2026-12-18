// codechi:test rit
use super::rank_fixture::{ids, node, RankIndex};
use super::{search_nodes_core, search_nodes_on_catalog, NodeCatalog, SearchLimit, SearchOptions};

#[test]
fn rit_search_on_catalog_keeps_the_loaded_candidates_until_refresh() {
    let index = RankIndex::new("on-catalog", &[node("old", "alphaBeta", "a.rs")], false);
    let mut catalog = NodeCatalog::default();
    catalog.refresh(&index.store).unwrap();
    index.write_more(&[node("new", "alpha", "b.rs")]);

    let options = SearchOptions::default();
    let snapshot = search_nodes_on_catalog(
        &index.store,
        &catalog,
        &mut None,
        "alpha",
        &options,
        SearchLimit::Count(10),
    )
    .unwrap();
    assert_eq!(ids(&snapshot, |hit| &hit.node.id), ["old"]);

    let refreshed = search_nodes_core(
        &index.store,
        &mut catalog,
        &mut None,
        "alpha",
        &options,
        SearchLimit::Count(10),
    )
    .unwrap();
    assert_eq!(ids(&refreshed, |hit| &hit.node.id), ["new", "old"]);
}
