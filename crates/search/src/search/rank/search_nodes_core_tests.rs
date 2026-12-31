// codechi:test zit
//! `search_nodes_core`: on `SearchLimit::Count(n)` it answers as `search_nodes` with `limit: n`, on every source;
//! on `SearchLimit::Js(L)` it answers with the fork's reading of L.

use super::node_catalog::NodeCatalog;
use super::rank_fixture::{node, of_kind, RankIndex};
use super::search_limit::SearchLimit;
use super::search_nodes::search_nodes;
use super::search_nodes_core::search_nodes_core;
use super::search_options::SearchOptions;
use super::search_result::SearchResult;
use ::shared::NodeKind;

fn fixture(label: &str, sidecar: bool) -> RankIndex {
    let nodes = [
        node("a1", "alpha", "src/a.rs"),
        node("a2", "alphaBeta", "src/a.rs"),
        node("a3", "alphaBetaGamma", "lib/b.rs"),
        of_kind(NodeKind::Class, node("d", "delta", "lib/b.rs")),
        node("b", "beta", "lib/b.rs"),
    ];
    RankIndex::new(label, &nodes, sidecar)
}

fn core(index: &mut RankIndex, query: &str, options: &SearchOptions, limit: SearchLimit) -> Vec<SearchResult> {
    let mut catalog = NodeCatalog::default();
    search_nodes_core(&index.store, &mut catalog, &mut index.reader, query, options, limit).unwrap()
}

fn today(index: &mut RankIndex, query: &str, options: &SearchOptions) -> Vec<SearchResult> {
    let mut catalog = NodeCatalog::default();
    search_nodes(&index.store, &mut catalog, &mut index.reader, query, options).unwrap()
}

#[test]
fn rit_a_count_answers_as_search_nodes_on_every_source() {
    for sidecar in [true, false] {
        let mut index = fixture(&format!("core-count-{sidecar}"), sidecar);
        // FTS or LIKE, fuzzy (`xeta`), filter-only with and without fields, the raw empty query.
        for query in ["alpha", "xeta", "kind:function", "kind:function path:src", "alpha path:src", ""] {
            for n in [0, 1, 2, 10] {
                let options = SearchOptions {
                    limit: n,
                    ..SearchOptions::default()
                };
                let got = core(&mut index, query, &options, SearchLimit::Count(n));
                assert_eq!(got, today(&mut index, query, &options), "{query:?}, n {n}, sidecar {sidecar}");
            }
        }
    }
}

#[test]
fn rit_a_js_limit_reads_the_fork_number_not_the_options_limit() {
    let mut index = fixture("core-js", false);
    let options = SearchOptions::default();
    // LIKE binds NaN: SQLite's datatype mismatch.
    let mut catalog = NodeCatalog::default();
    let got = search_nodes_core(
        &index.store,
        &mut catalog,
        &mut index.reader,
        "alpha",
        &options,
        SearchLimit::Js(f64::NAN),
    );
    assert_eq!(got, Err("datatype mismatch".to_string()));
    // LIKE with no limit, then slice(0, -1): the last of a1 a2 a3 dropped.
    let ids: Vec<String> = core(&mut index, "alpha", &options, SearchLimit::Js(-1.0))
        .into_iter()
        .map(|hit| hit.node.id)
        .collect();
    assert_eq!(ids, ["a1", "a2"]);
}
