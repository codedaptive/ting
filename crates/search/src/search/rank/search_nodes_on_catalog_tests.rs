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

#[test]
fn rit_supplement_follows_an_equal_scoring_source_hit() {
    let nodes = [
        ::shared::Node { start_line: 1, ..node("supplement", "alpha", "same.rs") },
        ::shared::Node { start_line: 2, ..node("source", "alpha", "same.rs") },
    ];
    for reversed in [false, true] {
        let mut rows = nodes.clone();
        if reversed { rows.reverse(); }
        let mut index = RankIndex::new("source-before-supplement", &rows, true);
        index.writer.rebuild(&[nodes[1].clone()]).unwrap();
        index.reader = crate::search::corpus::SearchReader::open(&index.dir.join(::store::location::DATABASE_FILENAME)).unwrap();
        let mut catalog = NodeCatalog::default();
        catalog.refresh(&index.store).unwrap();
        let got = search_nodes_on_catalog(&index.store, &catalog, &mut index.reader, "alpha", &SearchOptions::default(), SearchLimit::Count(1)).unwrap();
        assert_eq!(ids(&got, |hit| &hit.node.id), ["source"], "reversed {reversed}");
    }
}

#[test]
fn rit_final_limit_preserves_each_sources_tie_order() {
    let nodes: Vec<_> = (1..=6).map(|i| ::shared::Node {
        start_line: i,
        ..node(&format!("n{}", 7 - i), "alpha", "same.rs")
    }).collect();
    for (query, sidecar) in [("alpha", true), ("lph", false), ("alpxa", false), ("kind:function", false)] {
        for reversed in [false, true] {
            let mut rows = nodes.clone();
            if reversed { rows.reverse(); }
            let mut index = RankIndex::new("final-tied-key", &rows, sidecar);
            let mut catalog = NodeCatalog::default();
            catalog.refresh(&index.store).unwrap();
            let got = search_nodes_on_catalog(&index.store, &catalog, &mut index.reader, query, &SearchOptions::default(), SearchLimit::Count(2)).unwrap();
            assert_eq!(ids(&got, |hit| &hit.node.id), ["n6", "n5"], "query {query}, reversed {reversed}");
        }
    }
}
