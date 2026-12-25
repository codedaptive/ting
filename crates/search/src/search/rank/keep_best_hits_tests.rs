// codechi:test zut
use super::keep_best_hits::keep_best_hits;
use super::rank_fixture::node;
use super::SearchResult;

#[test]
fn keep_best_hits_orders_scores_stably_and_truncates() {
    for (kept, expected) in [
        (4, vec!["high", "z", "a", "low"]),
        (2, vec!["high", "z"]),
        (1, vec!["high"]),
    ] {
        let mut hits = vec![
            SearchResult { node: node("z", "name", "z.rs"), score: 1.0 },
            SearchResult { node: node("low", "name", "a.rs"), score: 0.0 },
            SearchResult { node: node("a", "name", "a.rs"), score: 1.0 },
            SearchResult { node: node("high", "name", "z.rs"), score: 2.0 },
        ];
        keep_best_hits(&mut hits, kept);
        assert_eq!(hits.iter().map(|hit| hit.node.id.as_str()).collect::<Vec<_>>(), expected, "kept {kept}");
    }
}
