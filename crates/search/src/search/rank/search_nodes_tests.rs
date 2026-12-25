// codechi:test rit
//! `search_nodes`: the sources in turn, the supplement, the rescoring and the cut, over a real index.

use std::sync::Arc;

use super::node_catalog::NodeCatalog;
use super::rank_fixture::{node, of_kind, RankIndex};
use super::search_nodes::search_nodes;
use super::search_options::SearchOptions;
use super::search_result::SearchResult;
use ::shared::Node;
use ::shared::NodeKind;
use ::store::location::{search_index_file_path, DATABASE_FILENAME};

fn search(index: &mut RankIndex, query: &str, options: &SearchOptions) -> Vec<SearchResult> {
    let mut catalog = NodeCatalog::default();
    search_nodes(
        &index.store,
        &mut catalog,
        &mut index.reader,
        query,
        options,
    )
    .unwrap()
}

fn names(results: &[SearchResult]) -> Vec<&str> {
    results.iter().map(|r| r.node.name.as_str()).collect()
}

fn limit(limit: usize) -> SearchOptions {
    SearchOptions {
        limit,
        ..SearchOptions::default()
    }
}

#[test]
fn rit_without_a_sidecar_like_finds_camel_case_parts_and_fuzzy_finds_typos() {
    let nodes = [
        node("1", "signInWithGoogle", "a.rs"),
        node("2", "getUser", "b.rs"),
    ];
    let mut index = RankIndex::new("search-no-fts", &nodes, false);
    assert!(index.reader.is_none());
    assert_eq!(
        names(&search(&mut index, "signIn", &limit(10))),
        ["signInWithGoogle"]
    );
    assert_eq!(
        names(&search(&mut index, "getUsre", &limit(10))),
        ["getUser"]
    );
    // A sidecar would find `getUser` for `get`; LIKE does too, as a name prefix.
    assert_eq!(names(&search(&mut index, "get", &limit(10))), ["getUser"]);
}

#[test]
fn rit_an_exact_name_cut_off_by_the_fts_fetch_is_supplemented_and_ranked_first() {
    // 100 nodes `getBeanX<i>` tie with `getBean` on bm25 and come first in row order, so the FTS fetch of
    // max(1 * 5, 100) rows stops before `getBean`; the supplement brings it back and the name bonus puts it on top.
    let mut nodes: Vec<Node> = (0..100)
        .map(|i| {
            node(
                &format!("x{i}"),
                &format!("getBeanX{i:02}"),
                &format!("x{i}.rs"),
            )
        })
        .collect();
    nodes.push(node("bean", "getBean", "y.rs"));
    let mut index = RankIndex::new("search-supplement", &nodes, true);
    let got = search(&mut index, "getBean", &limit(1));
    assert_eq!(names(&got), ["getBean"]);
}

#[test]
fn rit_an_empty_query_keeps_the_filter_only_order_and_length() {
    let nodes: Vec<Node> = (0..7)
        .map(|i| node(&format!("n{i}"), &format!("name{}", 6 - i), "a.rs"))
        .collect();
    let mut index = RankIndex::new("search-empty", &nodes, true);
    let got = search(&mut index, "", &limit(1));
    // limit * 5 rows by name, score 1, not rescored or cut to the limit.
    assert_eq!(names(&got), ["name0", "name1", "name2", "name3", "name4"]);
    assert!(got.iter().all(|r| r.score == 1.0));
}

#[test]
fn rit_a_filter_only_query_is_rescored_with_the_raw_query_and_cut() {
    let nodes = [
        of_kind(NodeKind::Class, node("c1", "Zeta", "a.rs")),
        node("f", "alpha", "a.rs"),
        of_kind(NodeKind::Class, node("c2", "Beta", "a.rs")),
    ];
    let mut index = RankIndex::new("search-filters", &nodes, true);
    let got = search(&mut index, "kind:class", &limit(1));
    assert_eq!(names(&got), ["Beta"]);
    // 1 + kind_bonus(class) 8, no path or name bonus for `kind:class`.
    assert_eq!(got[0].score, 9.0);
    assert!(search(&mut index, "path:nowhere alpha", &limit(10)).is_empty());
}

#[test]
fn rit_a_deprioritized_path_loses_to_the_same_name_elsewhere() {
    let nodes = [
        node("v", "render", "vendor/lib.rs"),
        node("s", "render", "web/app.rs"),
    ];
    let mut index = RankIndex::new("search-depr", &nodes, true);
    assert_eq!(search(&mut index, "render", &limit(10))[0].node.id, "v");
    let options = SearchOptions {
        deprioritized: Some(Arc::new(|path: &str| path.starts_with("vendor/"))),
        ..limit(10)
    };
    assert_eq!(search(&mut index, "render", &options)[0].node.id, "s");
}

#[test]
fn rit_a_discarded_sidecar_is_dropped_and_the_search_falls_back() {
    let nodes = [node("1", "signInWithGoogle", "a.rs")];
    let mut index = RankIndex::new("search-discarded", &nodes, true);
    let db = index.dir.join(DATABASE_FILENAME);
    index.writer.discard(&search_index_file_path(&db)).unwrap();
    assert_eq!(
        names(&search(&mut index, "signIn", &limit(10))),
        ["signInWithGoogle"]
    );
    assert!(index.reader.is_none());
}
