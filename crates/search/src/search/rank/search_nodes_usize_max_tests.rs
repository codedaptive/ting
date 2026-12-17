// codechi:test rit
//! `search_nodes` with `limit: usize::MAX`: the usize path multiplies the limit only where the source reaches its
//! page size (filter-only's `limit * 5`, FTS's `(limit * 5).max(100)` at its final take, fuzzy's `(limit * 2).max(50)`
//! cap without field filters). A search answered before that point, or by LIKE, reads LIKE's limit as it is and is
//! not cut.

use super::node_catalog::NodeCatalog;
use super::rank_fixture::{node, RankIndex};
use super::search_nodes::search_nodes;
use super::search_options::SearchOptions;
use ::shared::Node;
use ::store::location::DATABASE_FILENAME;

fn search(index: &mut RankIndex, query: &str) -> Vec<String> {
    let options = SearchOptions {
        limit: usize::MAX,
        ..SearchOptions::default()
    };
    let mut catalog = NodeCatalog::default();
    let got = search_nodes(&index.store, &mut catalog, &mut index.reader, query, &options).unwrap();
    got.into_iter().map(|hit| hit.node.id).collect()
}

fn alphas() -> [Node; 4] {
    [
        node("a1", "alpha", "src/a.rs"),
        node("a2", "alphaBeta", "src/a.rs"),
        node("a3", "alphaBetaGamma", "lib/b.rs"),
        node("o", "other", "lib/b.rs"),
    ]
}

#[test]
fn rit_a_like_answered_query_with_the_largest_limit_returns_every_like_hit() {
    // No sidecar: no FTS; LIKE finds three, so no fuzzy.
    let mut index = RankIndex::new("search-usize-max", &alphas(), false);
    assert!(index.reader.is_none());
    // a1 exact (+80), a2 and a3 by prefix bonus (+27, +21); uncut.
    assert_eq!(search(&mut index, "alpha"), ["a1", "a2", "a3"]);
}

#[test]
fn rit_a_text_with_no_fts_phrase_reaches_like_without_an_fts_page() {
    let nodes = [
        node("h", "handle", "src/a.rs"),
        node("t", "andThen", "src/a.rs"),
        node("o", "other", "lib/b.rs"),
    ];
    let mut index = RankIndex::new("search-usize-max-and", &nodes, true);
    assert!(index.reader.is_some());
    // `AND` is an FTS operator: no phrases, so FTS answers nothing before its page size (queries.ts:2160-2162).
    // LIKE `%AND%` folds ASCII case: andThen (0.9, starts) and handle (0.8, contains); rescored with `AND`, andThen
    // 0.9 + 10 + 23 (prefix bonus, 3 of 7) = 33.9, handle 0.8 + 10 + 10 (contains) = 20.8; uncut.
    assert_eq!(search(&mut index, "AND"), ["t", "h"]);
    assert!(index.reader.is_some());
}

#[test]
fn rit_a_sidecar_read_that_fails_drops_the_reader_and_falls_back_to_like() {
    let mut index = RankIndex::new("search-usize-max-discarded", &alphas(), true);
    let db = index.dir.join(DATABASE_FILENAME);
    index.writer.discard(&db).unwrap();
    // The sidecar read fails before FTS reaches its page size; the error is swallowed as the fork's caught FTS error
    // (queries.ts:2214), the reader dropped, and LIKE answers a1 a2 a3 as without a sidecar.
    assert_eq!(search(&mut index, "alpha"), ["a1", "a2", "a3"]);
    assert!(index.reader.is_none());
}
